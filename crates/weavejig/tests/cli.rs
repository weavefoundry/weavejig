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
        stderr(&output).contains("cannot read B.java: it is not UTF-8: byte 0xE9 on line 1"),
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
fn rules_are_selected_by_group() {
    let source =
        "class A {\n  boolean b(String s) { return s.equals(null); }\n  int c = 12345;\n}\n";
    let config = "[lint]\nselect = [\"pmd:errorprone\", \"magic-number\"]\n\n[lint.per-file-ignores]\n\"test/**\" = [\"pmd\"]\n";
    let dir = project(
        "rule_groups",
        &[
            ("weavejig.toml", config),
            ("A.java", source),
            ("test/A.java", source),
        ],
    );
    let found = |path: &str| {
        let output = weavejig(&dir, &["check", path]);
        let text = stdout(&output);
        (
            text.contains(": equals-null: "),
            text.contains(": magic-number: "),
        )
    };
    assert_eq!(found("A.java"), (true, true));
    assert_eq!(found("test/A.java"), (false, true));

    let listed = stdout(&weavejig(&dir, &["rules", "pmd:errorprone"]));
    assert!(listed.contains("\nequals-null "), "{listed}");
    assert!(!listed.contains("\nmagic-number "), "{listed}");

    let output = weavejig(&dir, &["check", "--select", "MagicNumber"]);
    assert_eq!(output.status.code(), Some(2));
    let error = stderr(&output);
    assert!(error.contains("did you mean `magic-number`?"), "{error}");
}

#[test]
fn a_configuration_inside_a_jar_is_pointed_out() {
    let dir = project("bundled", &[]);
    let output = weavejig(&dir, &["migrate", "/google_checks.xml"]);
    assert_eq!(output.status.code(), Some(2));
    let error = stderr(&output);
    let command = "unzip -p checkstyle-<version>.jar google_checks.xml > google_checks.xml";
    assert!(error.contains(command), "{error}");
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
    <module name="MatchXpath"/>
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
    assert!(notes.contains("which WeaveJig does not have: MatchXpath"));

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
fn diffs_show_what_would_change() {
    let dir = project("diffs", &[("A.java", UNTIDY), ("Ok.java", "class Ok {}\n")]);
    let output = weavejig(&dir, &["format", "--diff"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("--- A.java\n+++ A.java\n@@ "), "{text}");
    assert!(text.contains("\n+    if (x > 0) x++;\n"), "{text}");
    assert!(!text.contains("Ok.java"), "{text}");
    let output = weavejig(&dir, &["check", "--diff", "--select", "upper-ell"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("\n+class A{long x=1L;"), "{text}");
    assert_eq!(fs::read_to_string(dir.join("A.java")).unwrap(), UNTIDY);
    assert_eq!(
        weavejig(&dir, &["format", "--diff", "Ok.java"])
            .status
            .code(),
        Some(0)
    );
}

#[test]
fn format_changes_only_the_lines_it_is_given() {
    let text = "class A {\nint a;\nint b;\n}\n";
    let dir = project("format_lines", &[("A.java", text)]);
    let output = weavejig(&dir, &["format", "--lines", "3", "A.java"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let formatted = fs::read_to_string(dir.join("A.java")).unwrap();
    assert_eq!(formatted, "class A {\nint a;\n  int b;\n}\n");
    let output = weavejig(&dir, &["format", "--lines", "3"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn format_reports_json() {
    let files = [
        ("A.java", UNTIDY),
        ("Bad.java", "class {}\n"),
        ("Ok.java", "class Ok {}\n"),
    ];
    let dir = project("format_json", &files);
    let output = weavejig(&dir, &["format", "--check", "--output-format", "json"]);
    assert_eq!(output.status.code(), Some(2));
    let report: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["changed"], serde_json::json!(["A.java"]));
    assert_eq!(report["diagnostics"][0]["file"], "Bad.java");
    assert_eq!(report["diagnostics"][0]["rule"], "syntax-error");
    assert_eq!(
        report["summary"],
        serde_json::json!({"changed": 1, "unchanged": 1, "failed": 1})
    );
}

#[test]
fn check_writes_what_services_read() {
    let dir = project("check_services", &[("a b/A.java", UNTIDY)]);
    let check = |format: &str| {
        let output = weavejig(
            &dir,
            &["check", "--select", "upper-ell", "--output-format", format],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        stdout(&output)
    };
    let github = check("github");
    assert!(
        github.starts_with(
            "::warning file=a b/A.java,line=1,endLine=1,col=16,endColumn=18,title=weavejig (upper-ell)::"
        ),
        "{github}"
    );
    let checkstyle = check("checkstyle");
    assert!(
        checkstyle.contains(
            "<file name=\"a b/A.java\">\n<error line=\"1\" column=\"16\" severity=\"warning\""
        ),
        "{checkstyle}"
    );
    let summary = check("summary");
    assert!(
        summary.starts_with("      1  upper-ell (1 fixable)\nFound 1 problem"),
        "{summary}"
    );
    let sarif: serde_json::Value = serde_json::from_str(&check("sarif")).unwrap();
    let run = &sarif["runs"][0];
    assert_eq!(run["tool"]["driver"]["rules"][0]["id"], "upper-ell");
    let result = &run["results"][0];
    assert_eq!(result["ruleId"], "upper-ell");
    let location = &result["locations"][0]["physicalLocation"];
    assert_eq!(location["artifactLocation"]["uri"], "a%20b/A.java");
    assert_eq!(location["region"]["startColumn"], 16);
    assert_eq!(
        result["fixes"][0]["artifactChanges"][0]["replacements"][0]["insertedContent"]["text"],
        "L"
    );
}

#[test]
fn stdin_can_stand_for_a_file() {
    let config = "exclude = [\"gen\"]\n[lint]\nselect = [\"upper-ell\"]\n\
                  [lint.per-file-ignores]\n\"**/test/**\" = [\"all\"]\n[format]\nstyle = \"aosp\"\n";
    let dir = project("stdin_filename", &[("sub/weavejig.toml", config)]);
    let check = |name: &str| {
        let output = weavejig_stdin(&dir, &["check", "-", "--stdin-filename", name], UNTIDY);
        (output.status.code(), stdout(&output))
    };
    let (code, text) = check("sub/A.java");
    assert_eq!(code, Some(1));
    assert!(text.starts_with("sub/A.java:1:16: upper-ell: "), "{text}");
    assert_eq!(check("sub/test/A.java").0, Some(0));
    assert_eq!(check("sub/gen/A.java").0, Some(0));
    let format = |name: &str| {
        let args = ["format", "-", "--stdin-filename", name];
        stdout(&weavejig_stdin(&dir, &args, "class A {\nint x;\n}\n"))
    };
    assert_eq!(format("sub/A.java"), "class A {\n    int x;\n}\n");
    assert_eq!(format("sub/gen/A.java"), "class A {\nint x;\n}\n");
}

#[test]
fn a_name_for_stdin_is_enough_to_read_it() {
    let dir = project("stdin_filename_alone", &[("Other.java", UNTIDY)]);
    for name in ["--stdin-filename=A.java", "--stdin-filename=sub/A.java"] {
        let output = weavejig_stdin(&dir, &["format", name], "class A{int x;}");
        assert_eq!(stdout(&output), "class A {\n  int x;\n}\n");
        let args = ["check", "--fix", "--select", "upper-ell", name];
        let output = weavejig_stdin(&dir, &args, UNTIDY);
        assert!(stdout(&output).starts_with("class A{long x=1L;"));
    }
    // It cannot be the name of files.
    for command in ["format", "check"] {
        for path in [".", "Other.java"] {
            let args = [command, path, "--stdin-filename", "A.java"];
            let output = weavejig_stdin(&dir, &args, UNTIDY);
            assert_eq!(output.status.code(), Some(2), "{}", stdout(&output));
            assert!(stderr(&output).contains("--stdin-filename"));
        }
    }
    assert_eq!(fs::read_to_string(dir.join("Other.java")).unwrap(), UNTIDY);
}

#[test]
fn excluded_directories_stay_out_even_when_named() {
    let config = "exclude = [\"build\", \"gen/**\"]\n";
    let dir = project(
        "build/exclude_named_directory",
        &[
            ("weavejig.toml", config),
            ("build/sub/A.java", UNTIDY),
            ("gen/sub/B.java", UNTIDY),
            ("src/C.java", "class C {}\n"),
        ],
    );
    for path in ["build", "build/", "build/sub", "./build", "gen", "gen/sub"] {
        let output = weavejig(&dir, &["check", path]);
        assert_eq!(stdout(&output), "No problems in 0 files.\n", "{path}");
    }
    // The configuration has no say over where it is itself.
    for path in [".", "src", "../exclude_named_directory"] {
        let output = weavejig(&dir, &["check", path]);
        assert_eq!(stdout(&output), "No problems in 1 file.\n", "{path}");
    }
    let output = weavejig(&dir.join("src"), &["check", "../.."]);
    assert_eq!(stdout(&output), "No problems in 1 file.\n");
}

#[test]
fn excluded_files_stay_out_even_when_named() {
    let config = "exclude = [\"gen/**\"]\n";
    let dir = project(
        "exclude_named",
        &[("weavejig.toml", config), ("gen/A.java", UNTIDY)],
    );
    let output = weavejig(&dir, &["check", "gen/A.java"]);
    assert_eq!(stdout(&output), "No problems in 0 files.\n");
}

#[test]
fn rules_are_described_by_any_of_their_names() {
    let dir = project("rules_describe", &[]);
    for name in ["magic-number", "MagicNumber", "MagicNumberCheck"] {
        let text = stdout(&weavejig(&dir, &["rules", name]));
        assert!(text.starts_with("magic-number\n"), "{text}");
        assert!(text.contains("Mirrors Checkstyle's MagicNumber."), "{text}");
        assert!(text.contains("ignore-hash-code-method = false"), "{text}");
    }
    let output = weavejig(&dir, &["rules", "no-such-rule"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn completions_are_for_the_command() {
    let dir = project("completions", &[]);
    let text = stdout(&weavejig(&dir, &["completions", "bash"]));
    assert!(text.contains("--output-format"), "{text}");
}

#[test]
fn language_server() {
    let dir = project(
        "server",
        &[("weavejig.toml", "[lint]\nselect = [\"upper-ell\"]\n")],
    );
    // `/dir` on Unix, `C:\\dir` on Windows.
    let dir_name = dir.display().to_string().replace('\\', "/");
    let uri = format!("file:///{}/A.java", dir_name.trim_start_matches('/'));
    let document = serde_json::json!({ "uri": uri });
    let all = serde_json::json!({
        "start": { "line": 0, "character": 0 },
        "end": { "line": 9, "character": 0 },
    });
    let messages = [
        serde_json::json!({ "id": 1, "method": "initialize", "params": { "capabilities": {} } }),
        serde_json::json!({ "method": "initialized", "params": {} }),
        serde_json::json!({ "method": "textDocument/didOpen", "params": { "textDocument": {
            "uri": uri, "languageId": "java", "version": 1,
            "text": "class A {\n  String s = \"𝄞\"; long x = 1l;\n}\n",
        } } }),
        serde_json::json!({ "id": 2, "method": "textDocument/formatting",
            "params": { "textDocument": document } }),
        serde_json::json!({ "id": 3, "method": "textDocument/codeAction",
            "params": { "textDocument": document, "range": all, "context": { "diagnostics": [] } } }),
        serde_json::json!({ "id": 4, "method": "textDocument/hover", "params": {} }),
        serde_json::json!({ "id": 5, "method": "shutdown" }),
    ];
    let mut input = String::new();
    for mut message in messages {
        message["jsonrpc"] = "2.0".into();
        let body = message.to_string();
        input.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
    }
    let output = weavejig_stdin(&dir, &["server"], &input);
    let text = stdout(&output);
    let answers: Vec<serde_json::Value> = text
        .split("Content-Length: ")
        .skip(1)
        .map(|part| serde_json::from_str(part.split_once("\r\n\r\n").unwrap().1).unwrap())
        .collect();
    let answer = |id: u32| answers.iter().find(|answer| answer["id"] == id).unwrap();
    assert_eq!(
        answer(1)["result"]["capabilities"]["positionEncoding"],
        "utf-16"
    );
    assert_eq!(
        answer(2)["result"],
        serde_json::json!([{
            "range": { "start": { "line": 1, "character": 0 }, "end": { "line": 2, "character": 0 } },
            "newText": "  String s = \"𝄞\";\n  long x = 1l;\n",
        }])
    );
    let action = &answer(3)["result"][0];
    assert_eq!(action["kind"], "quickfix");
    // The clef is two UTF-16 code units.
    assert_eq!(
        action["edit"]["changes"][&uri][0],
        serde_json::json!({
            "range": { "start": { "line": 1, "character": 29 }, "end": { "line": 1, "character": 30 } },
            "newText": "L",
        })
    );
    assert_eq!(answer(4)["error"]["code"], -32601);
    let published = answers
        .iter()
        .find(|answer| answer["method"] == "textDocument/publishDiagnostics")
        .unwrap();
    assert_eq!(published["params"]["version"], 1);
    assert_eq!(published["params"]["diagnostics"][0]["code"], "upper-ell");
}

#[test]
fn the_reference_of_rules_is_up_to_date() {
    use weavejig::reference::{MARKER, rules_markdown};
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/rules.md");
    let text = fs::read_to_string(path).unwrap();
    let (_, rules) = text.split_once(MARKER).unwrap();
    assert!(
        rules == rules_markdown(),
        "run `cargo xtask docs` to bring docs/rules.md up to date"
    );
}
