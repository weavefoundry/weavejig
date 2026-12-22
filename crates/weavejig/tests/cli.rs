//! End-to-end tests of the `weavejig` binary.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const UNTIDY: &str = "class A{long x=1l;void m(){if(x>0)x++;}}\n";
const TIDY: &str =
    "class A {\n  long x = 1L;\n\n  void m() {\n    if (x > 0) {\n      x++;\n    }\n  }\n}\n";

/// A fresh directory for one test, holding the given files.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn weavejig(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weavejig"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn weavejig_stdin(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weavejig"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn check_reports_problems_and_exits_1() {
    let dir = project(
        "check_reports",
        &[("src/A.java", UNTIDY), ("src/Ok.java", "class Ok {}\n")],
    );
    let output = weavejig(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("src/A.java:1:16: upper-ell: "), "{text}");
    assert!(text.contains("src/A.java:1:28: need-braces: "), "{text}");
    assert!(
        text.contains("src/A.java:1:38: one-statement-per-line: "),
        "{text}"
    );
    assert!(
        text.contains("Found 3 problems in 1 file (2 fixable with `--fix`)."),
        "{text}"
    );
}

#[test]
fn check_clean_project_exits_0() {
    let dir = project("check_clean", &[("A.java", TIDY)]);
    let output = weavejig(&dir, &["check", "."]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "No problems in 1 file.\n");
}

#[test]
fn check_json_has_exact_locations_and_fixes() {
    let dir = project("check_json", &[("A.java", UNTIDY)]);
    let output = weavejig(
        &dir,
        &["check", "--output-format", "json", "--select", "upper-ell"],
    );
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["version"], 1);
    assert_eq!(report["summary"]["files_checked"], 1);
    assert_eq!(report["summary"]["diagnostics"], 1);
    assert_eq!(report["summary"]["fixable"], 1);
    let diagnostic = &report["diagnostics"][0];
    assert_eq!(diagnostic["file"], "A.java");
    assert_eq!(diagnostic["rule"], "upper-ell");
    assert_eq!(diagnostic["severity"], "warning");
    assert_eq!(
        diagnostic["range"]["start"],
        serde_json::json!({"line": 1, "column": 16, "offset": 15})
    );
    assert_eq!(
        diagnostic["range"]["end"],
        serde_json::json!({"line": 1, "column": 18, "offset": 17})
    );
    // Applying the edit by byte offset fixes the problem.
    let edit = &diagnostic["fix"]["edits"][0];
    let (start, end) = (
        edit["range"]["start"]["offset"].as_u64().unwrap() as usize,
        edit["range"]["end"]["offset"].as_u64().unwrap() as usize,
    );
    let mut fixed = UNTIDY.to_string();
    fixed.replace_range(start..end, edit["replacement"].as_str().unwrap());
    assert!(fixed.contains("x=1L;"), "{fixed}");
}

#[test]
fn check_fix_rewrites_files() {
    let dir = project("check_fix", &[("A.java", UNTIDY)]);
    let output = weavejig(
        &dir,
        &["check", "--fix", "--select", "upper-ell,need-braces"],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("Fixed 2 problems."));
    let fixed = fs::read_to_string(dir.join("A.java")).unwrap();
    assert_eq!(fixed, "class A{long x=1L;void m(){if(x>0){ x++; }}}\n");
}

#[test]
fn syntax_errors_are_diagnostics() {
    let dir = project(
        "syntax_errors",
        &[("Bad.java", "class Bad {\n  int x = ;\n}\n")],
    );
    let output = weavejig(&dir, &["check", "--output-format", "json"]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["diagnostics"][0]["rule"], "syntax-error");
    assert_eq!(report["diagnostics"][0]["severity"], "error");
    assert_eq!(report["diagnostics"][0]["range"]["start"]["line"], 2);

    // The formatter refuses the file, leaves it alone, and says why.
    let output = weavejig(&dir, &["format"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Bad.java:2:11: syntax-error: expected an expression"));
    assert_eq!(
        fs::read_to_string(dir.join("Bad.java")).unwrap(),
        "class Bad {\n  int x = ;\n}\n"
    );
}

#[test]
fn format_rewrites_files_and_check_mode_does_not() {
    let untidy = "class A{int x;}\n";
    let dir = project("format", &[("A.java", untidy), ("B.java", "class B {}\n")]);

    let output = weavejig(&dir, &["format", "--check"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "Would reformat: A.java\n1 file would be reformatted, 1 unchanged.\n"
    );
    assert_eq!(fs::read_to_string(dir.join("A.java")).unwrap(), untidy);

    let output = weavejig(&dir, &["format"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "1 file reformatted, 1 unchanged.\n");
    assert_eq!(
        fs::read_to_string(dir.join("A.java")).unwrap(),
        "class A {\n  int x;\n}\n"
    );

    assert_eq!(
        weavejig(&dir, &["format", "--check"]).status.code(),
        Some(0)
    );
}

#[test]
fn an_unreadable_file_does_not_stop_the_others() {
    let dir = project(
        "unreadable",
        &[("A.java", "class A{int x;}\n"), ("C.java", UNTIDY)],
    );
    // Latin-1, not UTF-8.
    fs::write(dir.join("B.java"), b"class B { // caf\xe9\n}\n").unwrap();

    let output = weavejig(&dir, &["format"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("cannot read B.java"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        "2 files reformatted, 0 unchanged, 1 could not be formatted.\n"
    );

    let output = weavejig(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("cannot read B.java"),
        "{}",
        stderr(&output)
    );
    assert!(stdout(&output).contains("C.java:"), "{}", stdout(&output));
}

#[test]
fn stdin() {
    let dir = project("stdin", &[]);
    let output = weavejig_stdin(&dir, &["format", "-"], "class A{int x;}");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "class A {\n  int x;\n}\n");

    let output = weavejig_stdin(&dir, &["format", "--style", "aosp", "-"], "class A{int x;}");
    assert_eq!(stdout(&output), "class A {\n    int x;\n}\n");

    let output = weavejig_stdin(&dir, &["check", "-"], UNTIDY);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("<stdin>:1:16: upper-ell"));

    // With --fix, the fixed source is the output.
    let output = weavejig_stdin(
        &dir,
        &["check", "--fix", "--select", "upper-ell", "-"],
        UNTIDY,
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), UNTIDY.replace("1l", "1L"));
}

#[test]
fn configuration_file() {
    let config = "exclude = [\"generated/**\"]\n\n[format]\nstyle = \"aosp\"\n\n[lint]\nignore = [\"need-braces\", \"one-statement-per-line\"]\n";
    let dir = project(
        "configuration",
        &[
            ("weavejig.toml", config),
            ("src/A.java", UNTIDY),
            ("generated/G.java", UNTIDY),
        ],
    );
    // Found from a subdirectory, too.
    let output = weavejig(&dir.join("src"), &["check"]);
    let text = stdout(&output);
    assert!(text.contains("upper-ell"), "{text}");
    assert!(!text.contains("need-braces"), "{text}");

    let output = weavejig(&dir, &["check"]);
    assert!(
        !stdout(&output).contains("generated"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("Found 1 problem in 1 file"),
        "{}",
        stdout(&output)
    );

    // `exclude` is relative to the configuration file, wherever we run from.
    let output = weavejig(&dir.join("generated"), &["check"]);
    assert_eq!(stdout(&output), "No problems in 0 files.\n");
    let output = weavejig(&dir.join("src"), &["check", ".."]);
    assert!(
        !stdout(&output).contains("generated"),
        "{}",
        stdout(&output)
    );

    weavejig(&dir, &["format"]);
    assert!(
        fs::read_to_string(dir.join("src/A.java"))
            .unwrap()
            .contains("\n    long x = 1l;\n")
    );
    assert_eq!(
        fs::read_to_string(dir.join("generated/G.java")).unwrap(),
        UNTIDY
    );
}

#[test]
fn mistakes_exit_2_with_a_message() {
    let dir = project("mistakes", &[("A.java", TIDY)]);
    let output = weavejig(&dir, &["check", "--select", "no-such-rule"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("unknown lint rule `no-such-rule`"),
        "{}",
        stderr(&output)
    );

    let output = weavejig(&dir, &["check", "missing-dir"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("no such file or directory"),
        "{}",
        stderr(&output)
    );

    fs::write(dir.join("weavejig.toml"), "[lint]\nselcet = []\n").unwrap();
    let output = weavejig(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("invalid configuration file"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn rules_lists_every_rule() {
    let dir = project("rules", &[]);
    let output = weavejig(&dir, &["rules", "--output-format", "json"]);
    let rules: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let ids: Vec<&str> = rules
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert!(
        ids.contains(&"upper-ell") && ids.contains(&"need-braces"),
        "{ids:?}"
    );
    assert!(rules[0]["checkstyle"].is_string());
}

#[test]
fn rules_are_selected_and_configured() {
    let source = "class A {\n  int big = 12345;\n  int other = 7;\n}\n";
    let config = "[lint]\nextend-select = [\"magic-number\"]\n\n[lint.rules.magic-number]\nignore-numbers = [7]\n";
    let dir = project(
        "rule_options",
        &[("weavejig.toml", config), ("A.java", source)],
    );
    // An opt-in rule, switched on and configured by the file.
    let output = weavejig(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("A.java:2:13: magic-number: "), "{text}");
    assert!(!text.contains("A.java:3"), "{text}");

    // `--select` runs only what it names, not the file's `extend-select`.
    let output = weavejig(&dir, &["check", "--select", "upper-ell"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));

    // `--extend-select` replaces the file's `extend-select`.
    let output = weavejig(&dir, &["check", "--extend-select", "todo-comment"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));

    // A mistake in an option is reported, not ignored.
    let config = "[lint.rules.magic-number]\nignore-number = [7]\n";
    fs::write(dir.join("weavejig.toml"), config).unwrap();
    let output = weavejig(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("rule `magic-number` has no option `ignore-number`"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn per_file_ignores_and_suppressions() {
    let config = "[lint.per-file-ignores]\n\"src/test/**\" = [\"upper-ell\"]\n";
    let noisy = "class A {\n  long x = 1l;\n}\n";
    let quiet = "class B {\n  long x = 1l; // weavejig-ignore: upper-ell\n\n  @SuppressWarnings(\"weavejig:upper-ell\")\n  long y = 2l;\n}\n";
    let dir = project(
        "ignores",
        &[
            ("weavejig.toml", config),
            ("src/main/A.java", noisy),
            ("src/test/A.java", noisy),
            ("src/main/B.java", quiet),
        ],
    );
    let output = weavejig(&dir, &["check"]);
    let text = stdout(&output);
    assert!(text.contains("src/main/A.java:2:12: upper-ell: "), "{text}");
    assert!(text.contains("Found 1 problem in 1 file"), "{text}");

    // The glob is relative to the configuration file, wherever we run from.
    let output = weavejig(&dir.join("src/test"), &["check"]);
    assert_eq!(stdout(&output), "No problems in 1 file.\n");
}

#[test]
fn file_names_reach_the_rules() {
    let dir = project(
        "file_names",
        &[
            ("Wrong.java", "class Right {}\n"),
            ("Right.java", "class Right {}\n"),
        ],
    );
    let output = weavejig(&dir, &["check"]);
    let text = stdout(&output);
    assert!(
        text.contains("Wrong.java:1:1: outer-type-filename: "),
        "{text}"
    );
    assert!(text.contains("Found 1 problem in 1 file"), "{text}");
    // Standard input has no file name to compare with.
    let output = weavejig_stdin(&dir, &["check", "-"], "class Right {}\n");
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
}

#[test]
fn rules_list_says_what_can_be_configured() {
    let dir = project("rules_list", &[]);
    let output = weavejig(&dir, &["rules", "--output-format", "json"]);
    let rules: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let rules = rules.as_array().unwrap();
    let rule = |id: &str| rules.iter().find(|rule| rule["id"] == id).unwrap();
    assert_eq!(rule("need-braces")["default"], true);
    assert_eq!(rule("need-braces")["checkstyle"], "NeedBraces");
    assert_eq!(rule("need-braces")["pmd"], "ControlStatementBraces");
    let magic = rule("magic-number");
    assert_eq!(magic["default"], false);
    let option = magic["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|option| option["name"] == "ignore-numbers")
        .unwrap();
    assert_eq!(option["type"], "list of strings");
    assert_eq!(option["default"], serde_json::json!(["-1", "0", "1", "2"]));

    let output = weavejig(&dir, &["rules"]);
    let text = stdout(&output);
    assert!(
        text.lines()
            .any(|line| line.starts_with("magic-number") && line.contains("opt-in"))
    );
    assert!(
        text.lines()
            .any(|line| line.starts_with("need-braces") && line.contains("fix"))
    );
}

#[test]
fn migrate_converts_a_checkstyle_configuration() {
    let checkstyle = r#"<?xml version="1.0"?>
<!DOCTYPE module PUBLIC "-//Checkstyle//DTD Checkstyle Configuration 1.3//EN"
  "https://checkstyle.org/dtds/configuration_1_3.dtd">
<module name="Checker">
  <module name="RegexpSingleline">
    <property name="format" value="\s+$"/>
    <property name="message" value="Line has trailing spaces."/>
  </module>
  <module name="SuppressionFilter">
    <property name="file" value="${config_loc}/suppressions.xml"/>
  </module>
  <module name="TreeWalker">
    <module name="UpperEll"/>
    <module name="MissingJavadocMethod">
      <property name="scope" value="private"/>
    </module>
    <module name="Indentation"/>
    <module name="RequireThis"/>
  </module>
</module>
"#;
    let suppressions = r#"<?xml version="1.0"?>
<suppressions>
  <suppress checks="MissingJavadoc.*" files="[/\\]test[/\\]"/>
</suppressions>
"#;
    let source = "class A {\n  long x = 1l; \n\n  void m() {}\n}\n";
    let dir = project(
        "migrate",
        &[
            ("config/checkstyle.xml", checkstyle),
            ("config/suppressions.xml", suppressions),
            ("src/main/A.java", source),
            ("src/test/A.java", source),
        ],
    );

    // To standard output, with what did not carry over on standard error.
    let output = weavejig(&dir, &["migrate", "config/checkstyle.xml"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let toml = stdout(&output);
    assert!(toml.contains("  'missing-javadoc-method',\n  'regexp-singleline',\n  'upper-ell',\n"));
    // A check about layout is a rule like any other.
    assert!(toml.contains("  'indentation',\n"), "{toml}");
    assert!(toml.contains("[lint.rules.missing-javadoc-method]\nscope = 'private'\n"));
    assert!(toml.contains("[[lint.suppressions]]\nfiles = '[/\\\\]test[/\\\\]'\n"));
    let notes = stderr(&output);
    assert!(!notes.contains("layout"), "{notes}");
    assert!(notes.contains("note: no rule yet for: RequireThis"));

    // To a file, which is not replaced unless asked.
    let to_file = [
        "migrate",
        "config/checkstyle.xml",
        "--output",
        "weavejig.toml",
    ];
    assert_eq!(weavejig(&dir, &to_file).status.code(), Some(0));
    assert_eq!(fs::read_to_string(dir.join("weavejig.toml")).unwrap(), toml);
    let again = weavejig(&dir, &to_file);
    assert_eq!(again.status.code(), Some(2));
    assert!(stderr(&again).contains("pass `--force`"));
    let forced = [&to_file[..], &["--force"]].concat();
    assert_eq!(weavejig(&dir, &forced).status.code(), Some(0));

    // The result is what `check` then goes by: the same three rules, and
    // the test directory without the Javadoc one.
    let output = weavejig(&dir, &["check", "src"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let found = |file: &str, what: &str| {
        text.lines()
            .any(|line| line.starts_with(file) && line.contains(what))
    };
    assert!(found("src/main/A.java:2", "upper-ell"), "{text}");
    assert!(
        found("src/main/A.java:2", "Line has trailing spaces."),
        "{text}"
    );
    assert!(
        found("src/main/A.java:4", "missing-javadoc-method"),
        "{text}"
    );
    assert!(found("src/test/A.java:2", "upper-ell"), "{text}");
    assert!(
        !found("src/test/A.java:4", "missing-javadoc-method"),
        "{text}"
    );

    // Anything else is refused with a reason.
    let dir = project("migrate_other", &[("pom.xml", "<project/>")]);
    let output = weavejig(&dir, &["migrate", "pom.xml"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("neither a Checkstyle configuration nor a PMD ruleset"));
}

/// What the README's example configuration shows: severities, a message
/// and an `id` for one run of a rule, a file a rule reads, and comments
/// that switch rules off.
const LAYERED: &str = r#"[lint]
select = ["upper-ell", "regexp-singleline", "import-control"]
severity = "warning"
fail-on = "error"

[[lint.rules.regexp-singleline]]
format = 'System\.out\.println'
severity = "error"
message = "Use the logger."
id = "no-println"

[lint.rules.import-control]
file = "config/import-control.xml"

[[lint.suppression-comments]]
off = 'lint:off ([\w-]+)'
on = 'lint:on ([\w-]+)'
rules = '$1'

[[lint.suppression-comments]]
near = 'NOLINT\((\S+)\)'
lines = "+1"
rules = '$1'
"#;

const IMPORT_CONTROL: &str = r#"<?xml version="1.0"?>
<import-control pkg="com.acme">
  <allow pkg="java.util"/>
  <subpackage name="ui">
    <allow pkg="java.awt"/>
  </subpackage>
</import-control>
"#;

#[test]
fn severities_messages_and_comments_that_suppress() {
    let source = "package com.acme.ui;

class A {
  long a = 1l;
  // lint:off upper-ell
  long b = 2l;
  // lint:on upper-ell
  long c = 3l; // NOLINT(upper-ell)
  long d = 4l;
  long e = 5l;
  void m() { System.out.println(a); }
  void n() { System.out.println(b); } // NOLINT(no-println)
}
";
    let dir = project(
        "severities",
        &[
            ("weavejig.toml", LAYERED),
            ("config/import-control.xml", IMPORT_CONTROL),
            ("src/A.java", source),
        ],
    );
    let output = weavejig(&dir, &["check"]);
    let text = stdout(&output);
    let reported: Vec<&str> = text
        .lines()
        .filter(|line| line.contains(".java:"))
        .collect();
    assert_eq!(
        reported,
        [
            "src/A.java:4:12: upper-ell: long literal should use an upper-case `L` suffix [fixable]",
            "src/A.java:10:12: upper-ell: long literal should use an upper-case `L` suffix [fixable]",
            "src/A.java:11:14: regexp-singleline: Use the logger.",
        ],
        "{text}"
    );
    // One of them is an error, which is what `fail-on` asks for.
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("1 severe enough to fail"), "{text}");

    let output = weavejig(&dir, &["check", "--output-format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let severities: Vec<&str> = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|diagnostic| diagnostic["severity"].as_str().unwrap())
        .collect();
    assert_eq!(severities, ["warning", "warning", "error"]);

    // The run of the rule can be skipped by the `id` it was given, and
    // then only warnings are left: reported, with nothing to fail for.
    let output = weavejig(&dir, &["check", "--ignore", "no-println"]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("Found 2 problems"), "{text}");
    assert!(text.contains("none severe enough to fail"), "{text}");
}

#[test]
fn import_control_reads_the_rules_beside_the_configuration() {
    let allowed = "package com.acme.ui;

import java.awt.Color;
import java.util.List;

class A {}
";
    let layered = "package com.acme.model;

import java.awt.Color;
import java.sql.Connection;
import java.util.List;
import static java.util.Collections.emptyList;

class B {}
";
    let elsewhere = "package org.other;

import java.util.List;

class C {}
";
    let dir = project(
        "import_control",
        &[
            ("weavejig.toml", LAYERED),
            ("config/import-control.xml", IMPORT_CONTROL),
            ("src/com/acme/ui/A.java", allowed),
            ("src/com/acme/model/B.java", layered),
            ("src/org/other/C.java", elsewhere),
        ],
    );
    // From a directory below the configuration: the file it names is
    // still found from where the configuration is.
    let output = weavejig(&dir.join("src"), &["check"]);
    let text = stdout(&output);
    let reported: Vec<&str> = text
        .lines()
        .filter(|line| line.contains(".java:"))
        .collect();
    assert_eq!(
        reported,
        [
            "com/acme/model/B.java:3:1: import-control: the import of `java.awt.Color` is not allowed here by the project's import rules",
            "com/acme/model/B.java:4:1: import-control: the import of `java.sql.Connection` is not allowed here by the project's import rules",
            "org/other/C.java:1:1: import-control: the import rules in `config/import-control.xml` say nothing about the package `org.other`",
        ],
        "{text}"
    );

    // `path` is looked for in the whole path of a file, whatever part of
    // it the command line gives.
    let narrowed = LAYERED.replace(
        "file = \"config/import-control.xml\"\n",
        "file = \"config/import-control.xml\"\npath = '[/\\\\]src[/\\\\]com[/\\\\]'\n",
    );
    assert_ne!(narrowed, LAYERED);
    fs::write(dir.join("weavejig.toml"), narrowed).unwrap();
    let output = weavejig(&dir, &["check", "src"]);
    let text = stdout(&output);
    assert!(
        text.contains("src/com/acme/model/B.java:3:1: import-control"),
        "{text}"
    );
    assert!(!text.contains("org/other/C.java"), "{text}");

    // A file of rules that is not there is said once per file, not passed over.
    fs::remove_file(dir.join("config/import-control.xml")).unwrap();
    let output = weavejig(&dir, &["check", "src/com/acme/ui"]);
    let text = stdout(&output);
    assert!(
        text.contains(
            "import-control: the import rules in `config/import-control.xml` cannot be read"
        ),
        "{text}"
    );
}

#[test]
fn migrate_fills_in_the_properties_it_is_given() {
    let checkstyle = r#"<?xml version="1.0"?>
<module name="Checker">
  <module name="Translation"/>
  <module name="TreeWalker">
    <module name="ImportControl">
      <property name="file" value="${rules.dir}/import-control.xml"/>
    </module>
    <module name="LineLength">
      <property name="max" value="${line.max}" default="120"/>
    </module>
    <module name="UnusedLocalVariable"/>
    <module name="EmptyForInitializerPad"/>
  </module>
</module>
"#;
    let dir = project("migrate_properties", &[("checkstyle.xml", checkstyle)]);
    let output = weavejig(
        &dir,
        &[
            "migrate",
            "checkstyle.xml",
            "--property",
            "rules.dir=config",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let toml = stdout(&output);
    assert!(
        toml.contains("[lint.rules.import-control]\nfile = 'config/import-control.xml'\n"),
        "{toml}"
    );
    // A property that was not given has the configuration's default.
    assert!(
        toml.contains("[lint.rules.line-length]\nmax = 120\n"),
        "{toml}"
    );
    // Checkstyle's check of this name is PMD's rule with other options.
    assert!(
        toml.contains(
            "[lint.rules.unused-local-variable]\nignored-names = '[^\\s\\S]'\nrespect-suppress-warnings = false\ncheck-resources = false\ncompound-assignment-is-use = true\n"
        ),
        "{toml}"
    );
    let notes = stderr(&output);
    assert!(toml.contains("  'empty-for-initializer-pad',\n"), "{toml}");
    assert!(!notes.contains("layout"), "{notes}");
    assert!(
        notes.contains("note: left out, being about files that are not Java: Translation"),
        "{notes}"
    );
    assert!(!notes.contains("no rule yet"), "{notes}");

    // Without the property, the value is taken as written, and a note says so.
    let output = weavejig(&dir, &["migrate", "checkstyle.xml"]);
    let notes = stderr(&output);
    assert!(
        notes.contains("`--property name=value` sets one"),
        "{notes}"
    );
    // A property is a name and a value.
    let output = weavejig(
        &dir,
        &["migrate", "checkstyle.xml", "--property", "novalue"],
    );
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn readme_lists_every_rule() {
    let readme =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md")).unwrap();
    let dir = project("readme_rules", &[]);
    let output = weavejig(&dir, &["rules", "--output-format", "json"]);
    let rules: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    for rule in rules.as_array().unwrap() {
        let id = rule["id"].as_str().unwrap();
        let row = readme
            .lines()
            .find(|line| line.starts_with(&format!("| `{id}` |")))
            .unwrap_or_else(|| panic!("README.md has no row for `{id}` in its table of rules"));
        // The row says the same as the rule about its default and its fix.
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert_eq!(cells[3] == "yes", rule["default"] == true, "{id}: default");
        assert_eq!(cells[4] == "yes", rule["fixable"] == true, "{id}: fix");
    }
}
