//! The rules and options that projects' own Checkstyle configurations
//! turned out to need: what each reports, and what its options change.

use std::path::Path;

use weavejig_linter::{
    CommentFilter, Covers, Marks, Pattern, RawValue, RuleSet, Severity, Source, lint,
};
use weavejig_syntax::LineIndex;

fn rules_with(rule: &str, options: &[(&str, RawValue)]) -> RuleSet {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    rules
}

/// The 1-based lines `rule` reports in `text` with `options` set.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let rules = rules_with(rule, options);
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule, "{}", d.message);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

fn lines(rule: &str, text: &str) -> Vec<u32> {
    lines_with(rule, &[], text)
}

fn list(items: &[&str]) -> RawValue {
    RawValue::List(items.iter().map(|item| item.to_string()).collect())
}

fn string(text: &str) -> RawValue {
    RawValue::Str(text.to_string())
}

#[test]
fn multiple_string_literals() {
    let text = r#"@SuppressWarnings("dup")
class C {
  String a = "dup";
  String b = "dup" + "once" + "";
  String c = "" + "";
  String d = ", ";
  String e = ", ";
  String f = ", ";
}
"#;
    // Reported once, where the string first is; the annotation's does not
    // count, and the empty string may be repeated.
    assert_eq!(lines("multiple-string-literals", text), [3, 6]);
    assert_eq!(
        lines_with(
            "multiple-string-literals",
            &[("allowed-duplicates", RawValue::Int(2))],
            text
        ),
        [6]
    );
    assert_eq!(
        lines_with(
            "multiple-string-literals",
            &[("ignore-occurrence-context", list(&[]))],
            text
        ),
        [1, 6]
    );
    assert_eq!(
        lines_with(
            "multiple-string-literals",
            &[("ignore-strings-regexp", string("^\"(, )?\"$"))],
            text
        ),
        [3]
    );
    assert_eq!(
        lines_with(
            "multiple-string-literals",
            &[("ignore-strings-regexp", string("^$"))],
            text
        ),
        [3, 4, 6]
    );
}

#[test]
fn trailing_comment() {
    let text = "\
class C { // after code
  // on a line of its own
  int a; /* block */
  /* before */ int b;
  int c; // NOPMD
  void m() {
  } // closes m
  /* spans
     lines */ int d;
}
";
    // A comment that code follows on its line does not trail.
    assert_eq!(lines("trailing-comment", text), [1, 3, 5]);
    assert_eq!(
        lines_with(
            "trailing-comment",
            &[("legal-comment", string("^ NOPMD"))],
            text
        ),
        [1, 3]
    );
    // What may be before a comment is a pattern too.
    assert_eq!(
        lines_with("trailing-comment", &[("format", string("^\\s*$"))], text),
        [1, 3, 5, 7]
    );
}

#[test]
fn illegal_identifier_name() {
    let text = "\
class C {
  int var$ = 1, fine, record, yield;
  void permits(int sealed, int a$b) {}
  class Inner$Class {}
}
";
    assert_eq!(lines("illegal-identifier-name", text), [2, 3, 4]);
    assert_eq!(
        lines_with(
            "illegal-identifier-name",
            &[(
                "format",
                string("(?i)^(?!(record|yield|permits|sealed)$).+$")
            )],
            text
        ),
        [2, 2, 3, 3]
    );
    assert_eq!(
        lines_with(
            "illegal-identifier-name",
            &[("tokens", list(&["class"]))],
            text
        ),
        [4]
    );
}

#[test]
fn sealed_types_name_what_they_permit() {
    let text = "\
sealed class A permits B, C {}
final class B extends A {}
final class C extends A {}
sealed interface D {
  record E() implements D {}
}
@Deprecated
public sealed class F {
  final class G extends F {}
}
non-sealed class H extends A {}
";
    // Reported where the declaration starts: at its annotations.
    assert_eq!(lines("sealed-should-have-permits-list", text), [4, 7]);
}

#[test]
fn pattern_variables_are_not_assigned() {
    let text = "\
class C {
  void m(Object o) {
    if (o instanceof String s) {
      s = \"\";
      s += \"x\";
      use(s = \"y\");
    }
    if (o instanceof Integer i && i > 0) {
      i = 1;
    }
    switch (o) {
      case String t -> t = \"\";
      default -> {}
    }
  }
}
";
    // Only the variables of an `instanceof` count.
    assert_eq!(lines("pattern-variable-assignment", text), [4, 5, 6, 9]);
}

#[test]
fn unused_parameters_should_be_unnamed() {
    let catches = "\
class C {
  void m() {
    try { m(); } catch (Exception e) { }
    try { m(); } catch (Exception e) { e.printStackTrace(); }
    try { m(); } catch (final RuntimeException e) { int e2 = 1; }
    try { m(); } catch (Exception e) { e = null; }
  }
}
";
    assert_eq!(
        lines("unused-catch-parameter-should-be-unnamed", catches),
        [3, 5, 6]
    );
    let lambdas = "\
class C {
  java.util.function.Function<Integer, Integer> a = x -> 1;
  java.util.function.Function<Integer, Integer> b = x -> x;
  java.util.function.BiFunction<Integer, Integer, Integer> c = (x, y) -> y;
  java.util.function.BiFunction<Integer, Integer, Integer> d = (Integer x, Integer y) -> {
    return x;
  };
}
";
    assert_eq!(
        lines("unused-lambda-parameter-should-be-unnamed", lambdas),
        [2, 4, 5]
    );
}

#[test]
fn unused_local_variables_as_checkstyle_has_them() {
    let text = "\
class C {
  void m() throws Exception {
    int unusedCount = 1;
    int ignoredToo = 2;
    @SuppressWarnings(\"unused\")
    int marked = 3;
    int plain = 4;
    int added = 5;
    added += 1;
    int counted = 6;
    counted++;
    try (AutoCloseable lock = open()) {
      m();
    }
    int read = 7;
    use(read);
  }
}
";
    // PMD's rule: names and `@SuppressWarnings` excuse a variable.
    assert_eq!(lines("unused-local-variable", text), [7, 8, 10, 12]);
    // Checkstyle's check of the same name, as `migrate` sets it up.
    let checkstyle = [
        ("ignored-names", string("[^\\s\\S]")),
        ("respect-suppress-warnings", RawValue::Bool(false)),
        ("check-resources", RawValue::Bool(false)),
        ("compound-assignment-is-use", RawValue::Bool(true)),
    ];
    assert_eq!(
        lines_with("unused-local-variable", &checkstyle, text),
        [3, 4, 6, 7, 10]
    );
    assert_eq!(
        lines_with(
            "unused-local-variable",
            &[("ignored-names", string("^plain$|^read"))],
            text
        ),
        [3, 4, 8, 10, 12]
    );
}

#[test]
fn final_local_variable() {
    let text = "\
class C {
  void m(int p, int q, java.util.List<String> list) {
    int never = 1;
    int changed = 1;
    changed++;
    final int already = 1;
    int later;
    later = 2;
    int either;
    if (p > 0) {
      either = 1;
    } else {
      either = 2;
    }
    int twice;
    twice = 1;
    twice = 2;
    for (String each : list) {}
    for (int i = 0; i < p; i++) {}
    q = 3;
    try { m(p, q, list); } catch (RuntimeException e) {}
  }
}
";
    assert_eq!(lines("final-local-variable", text), [3, 7, 9]);
    assert_eq!(
        lines_with(
            "final-local-variable",
            &[("validate-enhanced-for-loop-variable", RawValue::Bool(true))],
            text
        ),
        [3, 7, 9, 18]
    );
    // Parameters: of the method, and of the `catch`.
    assert_eq!(
        lines_with(
            "final-local-variable",
            &[("tokens", list(&["parameter"]))],
            text
        ),
        [2, 2, 21]
    );
}

#[test]
fn javadoc_block_tag_location() {
    let text = "\
/**
 * Text with @since 1.0 in it, an address a@b.c and {@code @return} in code.
 *
 * @param <T> a real tag, with @throws inside
 */
class C<T> {
  /** One line with @deprecated in it and @custom, which is not Javadoc's. */
  int a;
}
";
    assert_eq!(lines("javadoc-block-tag-location", text), [2, 4, 7]);
    assert_eq!(
        lines_with(
            "javadoc-block-tag-location",
            &[("tags", list(&["custom"]))],
            text
        ),
        [7]
    );
}

#[test]
fn options_that_take_tokens() {
    let text = "\
class C {
  int f = 100;
  void m(int[] a) {
    if (a.length > 3) a[4] = 5;
    while (a[0] < 6) a[0]++;
    for (int i = 0; i < a.length; i++) a[i] = 0;
  }
}
";
    assert_eq!(lines("need-braces", text), [4, 5, 6]);
    assert_eq!(
        lines_with("need-braces", &[("tokens", list(&["if", "for"]))], text),
        [4, 6]
    );
    assert_eq!(
        lines_with(
            "need-braces",
            &[("allow-single-line-statement", RawValue::Bool(true))],
            text
        ),
        Vec::<u32>::new()
    );
}

#[test]
fn a_run_of_a_rule_has_its_own_severity_message_and_id() {
    let mut rules = RuleSet::from_selection(Some(&["todo-comment".to_string()]), &[])
        .unwrap()
        .with_severity(Severity::Info);
    rules
        .add_instance(
            "todo-comment",
            vec![
                ("format".to_string(), string("FIXME")),
                ("severity".to_string(), string("error")),
                ("message".to_string(), string("Fix it before the release.")),
                ("id".to_string(), string("fixme")),
            ],
        )
        .unwrap();
    let text = "// TODO: one\n// FIXME two\nclass C {}\n";
    let found = lint(text, &rules);
    let seen: Vec<(Severity, &str)> = found
        .iter()
        .map(|d| (d.severity, d.message.as_str()))
        .collect();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].0, Severity::Info);
    assert_eq!(seen[1], (Severity::Error, "Fix it before the release."));
    assert_eq!(rules.ids().collect::<Vec<_>>(), ["fixme"]);
    // Without the run that was named, the rule's first run is left.
    let rest = rules.without(&["fixme".to_string()]);
    assert_eq!(lint(text, &rest).len(), 1);
    // A severity is one of three.
    assert!(
        rules
            .set_option("todo-comment", "severity", string("fatal"))
            .is_err()
    );
}

#[test]
fn comments_switch_rules_off() {
    let text = "\
class C {
  long a = 1l;
  // CHECKSTYLE:OFF
  long b = 2l;
  // CHECKSTYLE:ON
  long c = 3l; // quiet: upper-ell
  long d = 4l;
  // begin magic-number
  long e = 5l;
  // end magic-number
}
";
    let upper_ell = |rules: &RuleSet| -> Vec<u32> {
        let index = LineIndex::new(text);
        lint(text, rules)
            .iter()
            .map(|d| index.line_col(text, d.range.start()).line)
            .collect()
    };
    let rules = RuleSet::from_selection(Some(&["upper-ell".to_string()]), &[]).unwrap();
    // Without configuration, Checkstyle's usual pair of comments.
    assert_eq!(upper_ell(&rules), [2, 6, 7, 9]);
    // With filters, those and nothing else.
    let filter = |marks: Marks| CommentFilter {
        marks,
        covers: Covers::Rules("$1".to_string()),
        ids: None,
        line_comments: true,
        block_comments: true,
        text: false,
    };
    let pattern = |text: &str| Pattern::new(text).unwrap();
    let near = filter(Marks::Near {
        comment: pattern("quiet: ([\\w-]+)"),
        lines: "+1".to_string(),
    });
    let pair = filter(Marks::Pair {
        off: pattern("begin ([\\w-]+)"),
        on: pattern("end ([\\w-]+)"),
    });
    let rules = rules.with_comment_filters(vec![near, pair]);
    // The pair names another rule, so line 9 is still reported.
    assert_eq!(upper_ell(&rules), [2, 4, 9]);
    // No filters at all: no comment suppresses.
    let rules = rules.with_comment_filters(Vec::new());
    assert_eq!(upper_ell(&rules), [2, 4, 6, 7, 9]);
}

/// The 1-based lines `rule` reports in `text`, which is the file at `path`.
fn lines_at(rule: &str, options: &[(&str, RawValue)], path: &str, text: &str) -> Vec<u32> {
    let rules = rules_with(rule, options);
    let index = LineIndex::new(text);
    lint(Source::new(text, Some(Path::new(path))), &rules)
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect()
}

const LICENSED: &str = "\
// Copyright 2024 Example
// Licensed to you.
package pkg;

class Licensed {
  void run() {
    System.out.println(1);
    System.out.println(2);
  }
}
";

#[test]
fn headers() {
    let header = [(
        "header",
        string("// Copyright 2024 Example\n// Licensed to you."),
    )];
    assert_eq!(lines_with("header", &header, LICENSED), []);
    // Nothing is asked until there is a header to ask for.
    assert_eq!(lines("header", "class C {}\n"), []);
    // The first line that differs is the one reported.
    let other = LICENSED.replace("to you", "to them");
    assert_eq!(lines_with("header", &header, &other), [2]);
    assert_eq!(
        lines_with(
            "header",
            &[header[0].clone(), ("ignore-lines", list(&["2"]))],
            &other
        ),
        []
    );
    // A file too short to hold the header is reported at its start.
    assert_eq!(
        lines_with("header", &header, "// Copyright 2024 Example\n"),
        [1]
    );
}

#[test]
fn a_required_pattern_may_be_limited_in_number() {
    let text = "// Copyright A\nclass C {}\n// Copyright B\n// Copyright C\n";
    let format = ("format", string("Copyright"));
    // By default any number of matches will do.
    assert_eq!(
        lines_with("regexp", std::slice::from_ref(&format), text),
        []
    );
    // A limit of 0 allows the one match and no more, as in Checkstyle.
    let once = [format.clone(), ("duplicate-limit", RawValue::Int(0))];
    assert_eq!(lines_with("regexp", &once, text), [3, 4]);
    let twice = [format.clone(), ("duplicate-limit", RawValue::Int(1))];
    assert_eq!(lines_with("regexp", &twice, text), [4]);
    let any = [format, ("duplicate-limit", RawValue::Int(-1))];
    assert_eq!(lines_with("regexp", &any, text), []);
}

#[test]
fn headers_that_are_patterns() {
    let header = (
        "header",
        string("^// Copyright \\d{4} \\w+$\n^// Licensed .*$\n^package"),
    );
    assert_eq!(
        lines_with("regexp-header", std::slice::from_ref(&header), LICENSED),
        []
    );
    let unlicensed = LICENSED.replace("// Licensed to you.\n", "");
    assert_eq!(
        lines_with("regexp-header", std::slice::from_ref(&header), &unlicensed),
        [2]
    );
    // A line of the header that may repeat may also be missing.
    assert_eq!(
        lines_with(
            "regexp-header",
            &[header, ("multi-lines", list(&["2"]))],
            &unlicensed
        ),
        []
    );
}

#[test]
fn headers_of_several_origins() {
    let headers = |headers: &[&str]| [("headers", list(headers))];
    let ours = "^// Copyright \\d{4} \\w+$\n^// Licensed .*$\n^package\n";
    let theirs = "^// Someone else's$\n\n^package";
    let rule = "multi-file-regexp-header";
    assert_eq!(lines_with(rule, &headers(&[]), LICENSED), []);
    assert_eq!(lines_with(rule, &headers(&[ours, theirs]), LICENSED), []);
    assert_eq!(lines_with(rule, &headers(&[theirs, ours]), LICENSED), []);
    let other = "// Someone else's\n\npackage p;\n";
    assert_eq!(lines_with(rule, &headers(&[ours, theirs]), other), []);
    // What is reported is how a file differs from the first header.
    let neither = "// Copyright 2020 Us\n\npackage p;\n";
    assert_eq!(lines_with(rule, &headers(&[ours, theirs]), neither), [2]);
    assert_eq!(lines_with(rule, &headers(&[theirs, ours]), neither), [1]);
    assert_eq!(
        lines_with(rule, &headers(&[ours, theirs]), "class C {}\n"),
        [1]
    );
}

#[test]
fn patterns_over_a_whole_file() {
    let format = ("format", string("System\\.out\\.println"));
    assert_eq!(
        lines_with("regexp-multiline", std::slice::from_ref(&format), LICENSED),
        [7, 8]
    );
    // Up to `maximum` matches are let be.
    assert_eq!(
        lines_with(
            "regexp-multiline",
            &[format.clone(), ("maximum", RawValue::Int(1))],
            LICENSED
        ),
        [8]
    );
    // With `minimum`, it is too few matches that is reported, once.
    assert_eq!(
        lines_with(
            "regexp-multiline",
            &[
                format,
                ("minimum", RawValue::Int(3)),
                ("maximum", RawValue::Int(9))
            ],
            LICENSED
        ),
        [1]
    );
    // A match may only span lines if the pattern says where they break,
    // or `.` is let match a break.
    let spanning = ("format", string("run\\(\\) \\{.*println"));
    assert_eq!(
        lines_with(
            "regexp-multiline",
            std::slice::from_ref(&spanning),
            LICENSED
        ),
        []
    );
    assert_eq!(
        lines_with(
            "regexp-multiline",
            &[spanning, ("match-across-lines", RawValue::Bool(true))],
            LICENSED
        ),
        [6]
    );
}

#[test]
fn patterns_for_file_names() {
    let upper = ("file-name-pattern", string("^[A-Z]"));
    let unmatched = ("match", RawValue::Bool(false));
    let options = [upper.clone(), unmatched.clone()];
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &options,
            "src/pkg/Licensed.java",
            LICENSED
        ),
        []
    );
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &options,
            "src/pkg/package-info.java",
            "package pkg;\n"
        ),
        [1]
    );
    // By default it is a match that is reported, and the name has its
    // extension.
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &[("file-name-pattern", string("\\.java$"))],
            "src/pkg/Licensed.java",
            LICENSED
        ),
        [1]
    );
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &[
                ("file-name-pattern", string("\\.java$")),
                ("ignore-file-name-extensions", RawValue::Bool(true))
            ],
            "src/pkg/Licensed.java",
            LICENSED
        ),
        []
    );
    // With both patterns, a file has to match both to be reported.
    let both = [
        ("folder-pattern", string("[\\\\/]generated$")),
        ("file-name-pattern", string("^Licensed")),
    ];
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &both,
            "src/pkg/Licensed.java",
            LICENSED
        ),
        []
    );
    assert_eq!(
        lines_at(
            "regexp-on-filename",
            &both,
            "src/generated/Licensed.java",
            LICENSED
        ),
        [1]
    );
}

#[test]
fn packages_and_their_files() {
    let annotated = "@Deprecated\npackage pkg;\n";
    assert_eq!(
        lines_at(
            "package-annotation",
            &[],
            "src/pkg/Annotated.java",
            annotated
        ),
        [2]
    );
    assert_eq!(
        lines_at(
            "package-annotation",
            &[],
            "src/pkg/package-info.java",
            annotated
        ),
        []
    );
    assert_eq!(
        lines_at(
            "missing-javadoc-package",
            &[],
            "src/pkg/package-info.java",
            annotated
        ),
        [2]
    );
    assert_eq!(
        lines_at(
            "missing-javadoc-package",
            &[],
            "src/pkg/package-info.java",
            "/** What the package is for. */\npackage pkg;\n"
        ),
        []
    );
    // Only `package-info.java` is where a package is described.
    assert_eq!(
        lines_at(
            "missing-javadoc-package",
            &[],
            "src/pkg/Annotated.java",
            annotated
        ),
        []
    );
}

#[test]
fn warnings_that_may_not_be_suppressed() {
    let text = r#"@SuppressWarnings("unchecked")
class C {
  @SuppressWarnings("")
  int a;

  @SuppressWarnings({"unchecked", "rawtypes"})
  void run(@SuppressWarnings("unchecked") int p) {}
}
"#;
    // Left alone, the rule only minds a warning with no name, which a
    // list of no warnings counts as.
    assert_eq!(lines("suppress-warnings", text), [3]);
    assert_eq!(
        lines("suppress-warnings", "@SuppressWarnings({})\nclass C {}\n"),
        [1]
    );
    let unchecked = ("format", string("^unchecked$"));
    assert_eq!(
        lines_with("suppress-warnings", std::slice::from_ref(&unchecked), text),
        [1, 6, 7]
    );
    assert_eq!(
        lines_with(
            "suppress-warnings",
            &[unchecked, ("tokens", list(&["class", "parameter"]))],
            text
        ),
        [1, 7]
    );
}

#[test]
fn qualifiers_that_are_not_needed() {
    let text = r#"package p;

import java.util.List;
import static java.util.Collections.emptyList;

class C {
  static final int LIMIT = 1;

  static void util() {}

  java.util.List<java.lang.String> a = java.util.Collections.emptyList();
  List<String> b = java.util.Collections.emptySet().isEmpty() ? null : null;

  void run(int LIMIT) {
    C.util();
    int x = C.LIMIT;
  }

  class Inner {
    void util() {}

    void run() {
      C.util();
      int x = C.LIMIT;
    }
  }
}
"#;
    let rule = "unnecessary-fully-qualified-name";
    // An imported class written in full, a class of `java.lang`, a method
    // imported statically; the class's own method, and its own field where
    // nothing nearer has the name.
    assert_eq!(lines(rule, text), [11, 11, 11, 15, 24]);
    // `Collections` itself is not imported: only the method was in scope.
    assert_eq!(
        lines_with(
            rule,
            &[("report-static-methods", RawValue::Bool(false))],
            text
        ),
        [11, 11, 24]
    );
    assert_eq!(
        lines_with(
            rule,
            &[("report-static-fields", RawValue::Bool(false))],
            text
        ),
        [11, 11, 11, 15]
    );
}

#[test]
fn imports_that_are_not_needed() {
    let text = r#"package p;

import java.io.File;
import java.io.File;
import java.lang.String;
import java.util.List;
import java.util.Map;
import java.util.Set;
import p.Other;
import static java.util.Collections.emptyList;
import static java.util.Collections.emptyMap;

/**
 * Sees {@link Set} as used, and {@link
 * Map#put(Object, Object)}.
 */
class C {
  File f;
  Object o = emptyList();
}
"#;
    // A duplicate, a class of `java.lang`, a name nothing uses, a class of
    // the file's own package, and a static import nothing uses.
    assert_eq!(lines("unnecessary-import", text), [4, 5, 6, 9, 11]);
}

#[test]
fn results_that_should_be_looked_at() {
    let text = r#"import java.io.InputStream;
import java.sql.ResultSet;

class C extends Thread {
  void run(ResultSet rows, InputStream in, Thread other, Runnable task) throws Exception {
    rows.next();
    if (rows.next()) {
      rows.next();
    }
    boolean more = rows.last();
    in.skip(4);
    long skipped = in.skip(4);
    other.run();
    task.run();
    run();
  }
}
"#;
    // PMD takes anything in an `if` as checked.
    assert_eq!(lines("check-result-set", text), [6, 10]);
    assert_eq!(lines("check-skip-result", text), [11]);
    assert_eq!(lines("dont-call-thread-run", text), [13, 15]);
}

#[test]
fn methods_that_only_call_the_one_above() {
    let text = r#"class Base {
  protected void a() {}

  void b() {}
}

class C extends Base {
  @Override
  protected void a() {
    super.a();
  }

  @Override
  public void b() {
    super.b();
  }

  @Override
  public String toString() {
    return super.toString();
  }

  @Override
  public final int hashCode() {
    return super.hashCode();
  }

  @Deprecated
  @Override
  public boolean equals(Object o) {
    return super.equals(o);
  }
}

class D extends Unseen {
  @Override
  public void a() {
    super.a();
  }
}
"#;
    // Not the method that makes the one above it public, the one that makes
    // it final, the one with an annotation of its own, or the one whose
    // class extends a class nobody has seen.
    assert_eq!(lines("useless-overriding-method", text), [9, 19]);
}

/// Comments in Markdown document a declaration, and refer to types.
#[test]
fn markdown_is_javadoc() {
    let text = "package p;

import a.Linked;
import a.Seen;
import a.Text;
import a.Unused;

/// Uses [Linked#go(int)] and [this][Text].
///
/// @see Seen
public class C {
  /// Goes.
  public void go(int a) {
    a++;
    a++;
  }

  // Not a doc comment.
  public void stop(int a) {
    a++;
    a++;
  }
}
";
    assert_eq!(lines("unused-imports", text), [6]);
    assert_eq!(lines("unnecessary-import", text), [6]);
    assert_eq!(lines("missing-javadoc-method", text), [19]);
    assert!(lines("missing-javadoc-type", text).is_empty());
}

#[test]
fn messages_are_one_line() {
    let long = "x".repeat(200);
    let text = format!(
        "class C {{ String a = \"\"\"\n  a\n  b\"\"\", b = \"\"\"\n  a\n  b\"\"\", c = \"{long}\", d = \"{long}\"; }}"
    );
    let found = lint(&text, &rules_with("multiple-string-literals", &[]));
    assert_eq!(found.len(), 2);
    for diagnostic in found {
        assert!(!diagnostic.message.contains('\n'), "{}", diagnostic.message);
        assert!(diagnostic.message.len() < 120, "{}", diagnostic.message);
    }
}
