//! Behaviour of each lint rule and its fix.

use std::path::Path;

use weavejig_linter::{
    RawValue, RuleSet, SYNTAX_ERROR, Selection, Source, SuppressionNames, all_rules, fix_all, lint,
};
use weavejig_syntax::LineIndex;

/// Lints `text` with one rule and returns the 1-based lines it reports.
fn lines(rule: &str, text: &str) -> Vec<u32> {
    let rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

/// Applies one rule's fixes and returns the fixed text.
fn fixed(rule: &str, text: &str) -> String {
    let rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    fix_all(text, &rules).text
}

#[test]
fn upper_ell() {
    let text = "class C {\n  long a = 1l;\n  long b = 0xFFl + 2L;\n  int l = 3;\n}\n";
    assert_eq!(lines("upper-ell", text), [2, 3]);
    assert_eq!(
        fixed("upper-ell", text),
        "class C {\n  long a = 1L;\n  long b = 0xFFL + 2L;\n  int l = 3;\n}\n"
    );
}

#[test]
fn avoid_star_import() {
    let text = "import java.util.*;\nimport static java.lang.Math.*;\nimport java.util.List;\n";
    assert_eq!(lines("avoid-star-import", text), [1, 2]);
}

#[test]
fn empty_statement() {
    let text = "class C {\n  ;\n  void m() {\n    ;\n    f();;\n    while (g());\n  }\n}\n";
    // Checkstyle reports a lone `;` among declarations too, as on line 2.
    assert_eq!(lines("empty-statement", text), [2, 4, 5, 6]);
    // The loop body is left alone: deleting it would change the loop.
    assert_eq!(
        fixed("empty-statement", text),
        "class C {\n  \n  void m() {\n    \n    f();\n    while (g());\n  }\n}\n"
    );
}

#[test]
fn need_braces() {
    let text = "\
class C {
  void m(int n) {
    if (n > 0) a();
    else b();
    if (n > 1) {
      a();
    } else if (n > 2) {
      b();
    }
    for (int i = 0; i < n; i++) a();
    for (int x : xs) a();
    while (n-- > 0);
    do a(); while (n < 0);
    while (n > 0) {
      a();
    }
  }
}
";
    assert_eq!(lines("need-braces", text), [3, 4, 10, 11, 12, 13]);
    let fixed = fixed("need-braces", text);
    assert!(
        fixed.contains("if (n > 0) { a(); }\n    else { b(); }"),
        "{fixed}"
    );
    assert!(fixed.contains("while (n-- > 0) {}"), "{fixed}");
    assert!(fixed.contains("do { a(); } while (n < 0);"), "{fixed}");
    assert!(lines("need-braces", &fixed).is_empty());
}

#[test]
fn need_braces_fixes_nested_bodies() {
    let text = "class C { void m() { if (a) if (b) c(); else d(); } }";
    let fixed = fixed("need-braces", text);
    assert_eq!(
        fixed,
        "class C { void m() { if (a) { if (b) { c(); } else { d(); } } } }"
    );
}

#[test]
fn modifier_order() {
    let text = "\
class C {
  final static int A = 1;
  static public void m() {}
  public static final int B = 2;
  @Deprecated public static int c;
  public @Deprecated static int d;
  public static @Nullable String e;
  synchronized static final private void n() {}
  private final @NonNull @Valid Foo f;
  public @A void g() {}
  public @A String h() { return null; }
  public @A class Inner {}
}
";
    // After a keyword, an annotation is out of place on a class and on a
    // method that returns nothing; elsewhere it may be annotating the type.
    assert_eq!(lines("modifier-order", text), [2, 3, 8, 10, 12]);
    let fixed = fixed("modifier-order", text);
    assert!(fixed.contains("static final int A"), "{fixed}");
    assert!(fixed.contains("public static void m"), "{fixed}");
    assert!(
        fixed.contains("private static final synchronized void n"),
        "{fixed}"
    );
    // A misplaced annotation has no automatic fix.
    assert_eq!(lines("modifier-order", &fixed), [10, 12]);
}

#[test]
fn modifier_order_handles_non_sealed() {
    let text = "final class A {}\nnon-sealed static class B {}\nstatic non-sealed class C {}\n";
    assert_eq!(lines("modifier-order", text), [2]);
    assert!(fixed("modifier-order", text).contains("static non-sealed class B"));
}

#[test]
fn array_type_style() {
    let text = "\
class C {
  int a[];
  int[] b;
  int c[], d;
  int[] e[];
  void m(String args[], int... rest) {
    for (int xs[] : grid) {}
  }
  int n()[] { return null; }
}
";
    assert_eq!(lines("array-type-style", text), [2, 4, 5, 6, 7, 9]);
    let fixed = fixed("array-type-style", text);
    assert!(fixed.contains("int[] a;"), "{fixed}");
    assert!(fixed.contains("int[][] e;"), "{fixed}");
    assert!(fixed.contains("String[] args,"), "{fixed}");
    assert!(fixed.contains("for (int[] xs : grid)"), "{fixed}");
    // With several declarators, moving the brackets would change `d`.
    assert!(fixed.contains("int c[], d;"), "{fixed}");
}

#[test]
fn syntax_errors_replace_rule_diagnostics() {
    let text = "class C { long a = 1l; void m() { if (x) y() } }";
    let diagnostics = lint(text, &RuleSet::all());
    assert!(!diagnostics.is_empty());
    assert!(diagnostics.iter().all(|d| d.rule == SYNTAX_ERROR));
    // Nothing is fixed in a file that does not parse.
    assert_eq!(fix_all(text, &RuleSet::all()).text, text);
}

#[test]
fn rule_selection() {
    assert!(RuleSet::from_selection(Some(&["no-such-rule".to_string()]), &[]).is_err());
    assert!(RuleSet::from_selection(None, &["no-such-rule".to_string()]).is_err());
    let rules = RuleSet::from_selection(None, &["upper-ell".to_string()]).unwrap();
    assert!(lint("class C { long a = 1l; }\n", &rules).is_empty());

    // Without a selection, the rules that are opt-in stay off.
    let defaults = RuleSet::defaults();
    assert!(defaults.meta("need-braces").is_some());
    assert!(defaults.meta("magic-number").is_none());
    assert!(defaults.len() < RuleSet::all().len());
    let select = |select: Option<&[&str]>, extend: &[&str], ignore: &[&str]| {
        let strings = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        RuleSet::new(&Selection {
            select: select.map(strings),
            extend_select: strings(extend),
            ignore: strings(ignore),
        })
        .unwrap()
    };
    assert_eq!(
        select(None, &["magic-number"], &[]).len(),
        defaults.len() + 1
    );
    assert_eq!(select(Some(&["all"]), &[], &[]).len(), all_rules().len());
    assert_eq!(
        select(Some(&["upper-ell"]), &["need-braces"], &["upper-ell"]).len(),
        1
    );
    assert!(select(Some(&["all"]), &[], &["all"]).is_empty());
    assert!(RuleSet::all().without(&["all".to_string()]).is_empty());
}

#[test]
fn fixing_everything_at_once_still_parses() {
    let text = "\
import java.util.*;
class C {
  final static long A = 10l;
  int xs[];
  void m(int n) {
    if (n > 0) xs[0]++;
    else for (;;) ;
    ;
  }
}
";
    // Two of the rules about layout ask for opposite things of an empty
    // block as they come, `{ }` and `{}`: `whitespace-around` is set as
    // the configurations that use both set it.
    let mut rules = RuleSet::all();
    for option in [
        "allow-empty-constructors",
        "allow-empty-methods",
        "allow-empty-types",
        "allow-empty-loops",
        "allow-empty-lambdas",
        "allow-empty-catches",
        "allow-empty-switch-block-statements",
    ] {
        rules
            .set_option("whitespace-around", option, RawValue::Bool(true))
            .unwrap();
    }
    let outcome = fix_all(text, &rules);
    assert!(
        weavejig_syntax::parse(&outcome.text).is_ok(),
        "{}",
        outcome.text
    );
    assert!(outcome.fixed >= 5, "{outcome:?}");
    // What is left has no fix: the wildcard import, for one.
    assert!(
        outcome.remaining.iter().all(|d| d.fix.is_none()),
        "{outcome:?}"
    );
    assert!(
        outcome
            .remaining
            .iter()
            .any(|d| d.rule == "avoid-star-import")
    );
}

/// Lints `text` with one rule, after setting some of its options.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect()
}

#[test]
fn options_change_what_a_rule_reports() {
    let text = "class C {\n  int a = 3;\n  int b = 7;\n  int c = 0x10;\n}\n";
    assert_eq!(lines("magic-number", text), [2, 3, 4]);
    let ignore = RawValue::List(vec!["3".to_string(), "16".to_string()]);
    assert_eq!(
        lines_with("magic-number", &[("ignore-numbers", ignore)], text),
        [3]
    );
    assert!(
        lines_with(
            "magic-number",
            &[("ignore-field-declaration", RawValue::Bool(true))],
            text
        )
        .is_empty()
    );

    let text = "class C {\n  void m() {\n    int a;\n\n    // c\n  }\n}\n";
    assert!(lines("method-length", text).is_empty());
    assert_eq!(
        lines_with("method-length", &[("max", RawValue::Int(4))], text),
        [2]
    );
    // Without blank and comment lines, the method is its braces and one statement.
    let short = [
        ("max", RawValue::Int(3)),
        ("count-empty", RawValue::Bool(false)),
    ];
    assert!(lines_with("method-length", &short, text).is_empty());

    assert_eq!(
        lines_with("file-length", &[("max", RawValue::Int(6))], text),
        [1]
    );
    assert!(lines_with("file-length", &[("max", RawValue::Int(7))], text).is_empty());

    let text = "class C {\n  void m() { System.out.println(1); }  \n}\n";
    assert!(lines("regexp-singleline", text).is_empty());
    let trailing = [("format", RawValue::Str(r"\s+$".to_string()))];
    assert_eq!(lines_with("regexp-singleline", &trailing, text), [2]);

    let text = "class C {\n  void set_x(int x) {}\n  void setY(int y) {}\n}\n";
    assert_eq!(lines("method-name", text), [2]);
    let snake = [("format", RawValue::Str("^[a-z_]+$".to_string()))];
    assert_eq!(lines_with("method-name", &snake, text), [3]);
}

#[test]
fn options_are_checked() {
    let mut rules = RuleSet::all();
    let error =
        |result: Result<(), weavejig_linter::SelectionError>| result.unwrap_err().to_string();
    assert_eq!(
        error(rules.set_option("line-length", "maximum", RawValue::Int(1))),
        "rule `line-length` has no option `maximum`; its options are `max`, `ignore-pattern`, `tab-width`"
    );
    assert_eq!(
        error(rules.set_option("line-length", "max", RawValue::Bool(true))),
        "option `max` of rule `line-length` must be an integer"
    );
    assert_eq!(
        error(rules.set_option("upper-ell", "max", RawValue::Int(1))),
        "rule `upper-ell` has no option `max`: it has no options"
    );
    assert!(
        error(rules.set_option("method-name", "format", RawValue::Str("(".into())))
            .starts_with("option `format` of rule `method-name` is not a valid regular expression")
    );
    assert_eq!(
        error(rules.set_option("no-such-rule", "max", RawValue::Int(1))),
        "unknown lint rule `no-such-rule`"
    );
    // The options of a rule that is switched off are still checked.
    let mut none = RuleSet::from_selection(Some(&[]), &[]).unwrap();
    assert!(
        none.set_option("line-length", "max", RawValue::Int(1))
            .is_ok()
    );
    assert!(
        none.set_option("line-length", "maxx", RawValue::Int(1))
            .is_err()
    );
    // One string will do for a list.
    assert!(
        rules
            .set_option("illegal-import", "packages", RawValue::Str("sun".into()))
            .is_ok()
    );
}

#[test]
fn every_rule_documents_itself() {
    for rule in all_rules() {
        let meta = rule.meta();
        assert!(
            !meta.summary.is_empty() && !meta.summary.ends_with('.'),
            "{}",
            meta.id
        );
        for option in meta.options {
            assert!(
                option
                    .name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-'),
                "{}: {}",
                meta.id,
                option.name
            );
            assert!(!option.help.is_empty(), "{}: {}", meta.id, option.name);
        }
    }
}

/// The lines `rule` reports in `text` when only `names` suppress.
fn unsuppressed(rule: &str, names: SuppressionNames, text: &str) -> Vec<u32> {
    let rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[])
        .unwrap()
        .with_suppression_names(names);
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect()
}

#[test]
fn suppressions() {
    let text = "\
class C {
  long a = 1l;
  long b = 2l; // weavejig-ignore: upper-ell
  // weavejig-ignore
  long c = 3l;
  long d = 4l; // weavejig-ignore: need-braces, other
  @SuppressWarnings(\"weavejig:upper-ell\")
  long e = 5l;
  @SuppressWarnings({\"unchecked\", \"weavejig\"})
  void m() {
    long f = 6l;
  }
  @SuppressWarnings(\"all\") long g = 7l;
  @SuppressWarnings(\"checkstyle:upperell\") long h = 8l;
  @SuppressWarnings(\"UpperEll\") long i = 9l;
  @SuppressWarnings(\"unchecked\") long j = 10l;
  // CHECKSTYLE:OFF
  long k = 11l;
  // CHECKSTYLE:ON
  long l = 12l;
  /* weavejig-ignore: upper-ell */
  long m = 13l;
  long n = 14l; // weavejig-ignored: not a marker
  /** Write {@code // weavejig-ignore} above a line to silence it. */
  long o = 15l;
  // note: weavejig-ignore: upper-ell
  long p = 16l;
}
";
    // A comment that only mentions the marker, as the last two do, is not
    // a suppression.
    assert_eq!(
        unsuppressed("upper-ell", SuppressionNames::default(), text),
        [2, 6, 16, 20, 23, 25, 27]
    );
    // Each tool's spellings can be switched off on their own.
    assert_eq!(
        unsuppressed("upper-ell", SuppressionNames::CHECKSTYLE, text),
        [2, 3, 5, 6, 8, 11, 16, 20, 22, 23, 25, 27]
    );
    assert_eq!(
        unsuppressed("upper-ell", SuppressionNames::NONE, text).len(),
        16
    );

    let file = "// weavejig-ignore-file: upper-ell\nclass C {\n  long a = 1l;\n  void m() { if (a > 0) a++; }\n}\n";
    assert!(unsuppressed("upper-ell", SuppressionNames::default(), file).is_empty());
    assert_eq!(
        unsuppressed("need-braces", SuppressionNames::default(), file),
        [4]
    );
    let everything = file.replace(": upper-ell", "");
    assert!(unsuppressed("need-braces", SuppressionNames::default(), &everything).is_empty());
}

#[test]
fn pmd_suppressions() {
    let text = "\
class C {
  void a(int n) { if (n > 0) n++; }
  void b(int n) { if (n > 0) n++; } // NOPMD
  @SuppressWarnings(\"PMD.ControlStatementBraces\")
  void c(int n) { if (n > 0) n++; }
  @SuppressWarnings(\"PMD\")
  void d(int n) { if (n > 0) n++; }
  @SuppressWarnings(\"PMD.SomethingElse\")
  void e(int n) { if (n > 0) n++; }
}
";
    assert_eq!(
        unsuppressed("need-braces", SuppressionNames::default(), text),
        [2, 9]
    );
    assert_eq!(
        unsuppressed("need-braces", SuppressionNames::PMD, text),
        [2, 9]
    );
    assert_eq!(
        unsuppressed("need-braces", SuppressionNames::CHECKSTYLE, text),
        [2, 3, 5, 7, 9]
    );
    // A rule that mirrors nothing of PMD's is not PMD's to switch off.
    let text = "class C {\n  int a = b ? 1 : 2; // NOPMD\n}\n";
    assert_eq!(
        unsuppressed(
            "avoid-inline-conditionals",
            SuppressionNames::default(),
            text
        ),
        [2]
    );
}

#[test]
fn rules_about_the_file_use_its_path() {
    let rules = RuleSet::from_selection(Some(&["outer-type-filename".to_string()]), &[]).unwrap();
    let text = "class Right {}\n";
    let at = |path: &str| lint(Source::new(text, Some(Path::new(path))), &rules).len();
    assert_eq!(at("src/Right.java"), 0);
    assert_eq!(at("src/Wrong.java"), 1);
    // Text that is not a file has no name to be wrong.
    assert!(lint(text, &rules).is_empty());
    // A later public type excuses the first.
    let text = "class Helper {}\npublic class Wrong {}\n";
    assert!(lint(Source::new(text, Some(Path::new("Wrong.java"))), &rules).is_empty());
}

#[test]
fn import_fixes_remove_whole_lines() {
    let text = "\
package p;

import java.lang.String;
import java.util.List;
import java.util.List;
import java.util.Map; import java.util.Set;
import p.Sibling;

class C {
  List<String> names;
  Set<Sibling> siblings;
}
";
    assert_eq!(lines("redundant-import", text), [3, 5, 7]);
    assert_eq!(lines("unused-imports", text), [3, 6]);
    let rules = RuleSet::from_selection(
        Some(&["redundant-import".to_string(), "unused-imports".to_string()]),
        &[],
    )
    .unwrap();
    assert_eq!(
        fix_all(text, &rules).text,
        "package p;\n\nimport java.util.List;\n import java.util.Set;\n\nclass C {\n  List<String> names;\n  Set<Sibling> siblings;\n}\n"
    );
}

#[test]
fn modifier_fixes() {
    let text = "\
interface I {
  public static final int A = 1;
  public abstract void m(final int x);
}
final class C {
  private final void p() {}
  int zero = 0, one = 1;
  String none = null;
  void q(int a, @Nullable String b, final int c) {
    try (final Reader r = open()) {}
  }
}
";
    assert_eq!(
        fixed("redundant-modifier", text),
        "\
interface I {
  int A = 1;
  void m(int x);
}
final class C {
  private void p() {}
  int zero = 0, one = 1;
  String none = null;
  void q(int a, @Nullable String b, final int c) {
    try (Reader r = open()) {}
  }
}
"
    );
    let initialized = fixed("explicit-initialization", text);
    assert!(initialized.contains("int zero, one = 1;"), "{initialized}");
    assert!(initialized.contains("String none;"), "{initialized}");
    let finals = fixed("final-parameters", text);
    assert!(
        finals.contains("void q(final int a, @Nullable final String b, final int c)"),
        "{finals}"
    );
    // Parameters of a method without a body are not asked to be final.
    assert!(finals.contains("void m(final int x);"), "{finals}");
    assert!(lines("final-parameters", &finals).is_empty());
}

#[test]
fn final_is_not_added_to_a_parameter_the_body_assigns() {
    let text = "\
class C {
  int f(int a, int b, int c, int d) {
    a = 1;
    b++;
    --c;
    return a + b + c + d;
  }
}
";
    // All four are reported; only the one left alone can be fixed.
    assert_eq!(lines("final-parameters", text), [2, 2, 2, 2]);
    let finals = fixed("final-parameters", text);
    assert!(
        finals.contains("int f(int a, int b, int c, final int d)"),
        "{finals}"
    );
}

#[test]
fn illegal_import_of_a_whole_package() {
    let text =
        "import sun.*;\nimport sun.misc.*;\nimport sunny.*;\nimport sun.misc.Unsafe;\nclass C {}\n";
    assert_eq!(lines("illegal-import", text), [1, 2, 4]);
}

#[test]
fn hexadecimal_digits_are_not_suffixes() {
    let text = "class C {\n  int mask = 0x0f;\n  long wide = 0x0dL;\n  int zero = 0x0;\n}\n";
    assert_eq!(lines("explicit-initialization", text), [4]);
    assert!(fixed("explicit-initialization", text).contains("int mask = 0x0f;"));
}

#[test]
fn negative_zero_keeps_its_initializer() {
    let text = "\
class C {
  double a = -0.0;
  float b = -0f;
  double c = -(-0.0);
  double d = +0.0;
  int e = -0;
  float f = -0;
}
";
    let rule = "redundant-field-initializer";
    // PMD reports them all; the first two are not fixed, as that would
    // turn negative zero into zero.
    assert_eq!(lines(rule, text), [2, 3, 4, 5, 6, 7]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("double a = -0.0;"), "{fixed}");
    assert!(fixed.contains("float b = -0f;"), "{fixed}");
    assert!(fixed.contains("double c;"), "{fixed}");
    assert!(fixed.contains("float f;"), "{fixed}");
}

#[test]
fn text_fixes() {
    assert_eq!(
        fixed("newline-at-end-of-file", "class C {}"),
        "class C {}\n"
    );
    assert_eq!(
        fixed("newline-at-end-of-file", "class C {\r\n}"),
        "class C {\r\n}\r\n"
    );
    assert_eq!(
        fixed("newline-at-end-of-file", "class C {}\n"),
        "class C {}\n"
    );
    assert!(lines("newline-at-end-of-file", "").is_empty());
    // After the constants of an enum, a second `;` is an empty statement.
    assert_eq!(
        fixed("empty-statement", "enum E {\n  A;\n  ;\n}\n"),
        "enum E {\n  A;\n  \n}\n"
    );
}

// --- Javadoc rules ---------------------------------------------------------------

#[test]
fn javadoc_belongs_to_what_follows_it() {
    let text = "\
/** Doc. */
public class C {
  /** Doc. */
  // a comment in between
  public int a;
  @Deprecated
  /** After the annotation. */
  public int b;
  public void m() {
    /** On a statement. */
    int x;
  }
  /** One. */
  /** Two. */
  public void n() {}
}
";
    assert_eq!(lines("javadoc-variable", text), [6]);
    assert_eq!(lines("missing-javadoc-method", text), [9]);
    assert_eq!(lines("invalid-javadoc-position", text), [7, 10, 13]);
}

#[test]
fn missing_javadoc_follows_visibility() {
    let text = "\
public class C {
  public void a() {}
  void b() {}
  @Override public String toString() { return \"\"; }
  static class N { public void c() {} }
  public interface I { void d(); }
  public int getE() { return 1; }
  public void f() {
    int x;
    int y;
    int z;
  }
}
";
    // Public, in types that are public all the way out.
    assert_eq!(lines("missing-javadoc-method", text), [2, 6, 7, 8]);
    assert_eq!(lines("missing-javadoc-type", text), [1, 6]);
    let all = [("scope", RawValue::Str("private".to_string()))];
    assert_eq!(
        lines_with("missing-javadoc-method", &all, text),
        [2, 3, 5, 6, 7, 8]
    );
    let long = [("min-line-count", RawValue::Int(2))];
    assert_eq!(lines_with("missing-javadoc-method", &long, text), [8]);
    let properties = [("allow-missing-property-javadoc", RawValue::Bool(true))];
    assert_eq!(
        lines_with("missing-javadoc-method", &properties, text),
        [2, 6, 8]
    );
}

#[test]
fn javadoc_method_tags() {
    let text = "\
class C {
  /**
   * Does.
   *
   * @param a the a
   * @param c nothing
   * @return
   */
  int m(int a, int b) throws Exception {
    throw new IllegalStateException();
  }

  /** {@inheritDoc} */
  int n(int a) { return a; }

  /** {@return the value} */
  int o() { return 1; }
}
";
    // The unused tag, the method for its `@return`, and `b`; then `o`.
    assert_eq!(lines("javadoc-method", text), [6, 9, 9, 17]);
    let lenient = [
        ("allow-missing-param-tags", RawValue::Bool(true)),
        ("allow-missing-return-tag", RawValue::Bool(true)),
    ];
    assert_eq!(lines_with("javadoc-method", &lenient, text), [6]);
    let inline = [("allow-inline-return", RawValue::Bool(true))];
    assert_eq!(lines_with("javadoc-method", &inline, text), [6, 9, 9]);
    let throws = [
        ("validate-throws", RawValue::Bool(true)),
        ("allow-missing-param-tags", RawValue::Bool(true)),
        ("allow-missing-return-tag", RawValue::Bool(true)),
    ];
    assert_eq!(lines_with("javadoc-method", &throws, text), [6, 9, 10]);
}

#[test]
fn javadoc_type_tags() {
    let text = "\
/**
 * A pair.
 *
 * @param <A> the a
 * @param first the first
 * @param third nothing
 * @apiNote unknown to Javadoc
 */
record Pair<A, B>(A first, B second) {}
";
    assert_eq!(lines("javadoc-type", text), [6, 7, 9, 9]);
    let unknown = [("allow-unknown-tags", RawValue::Bool(true))];
    assert_eq!(lines_with("javadoc-type", &unknown, text), [6, 9, 9]);
    let author = [("author-format", RawValue::Str("\\S".to_string()))];
    assert_eq!(lines_with("javadoc-type", &author, text), [6, 7, 9, 9, 9]);
}

#[test]
fn javadoc_paragraphs() {
    let text = "\
class C {
  /**
   * <p>First.
   *
   * Second.
   * <p>Third.
   *
   * <p> Fourth.
   *
   * <pre>
   * code
   *
   * more
   * </pre>
   */
  int a;
}
";
    assert_eq!(lines("javadoc-paragraph", text), [3, 4, 6, 8]);
    assert_eq!(
        fixed("javadoc-paragraph", text),
        "\
class C {
  /**
   * First.
   *
   * <p>Second.
   *
   * <p>Third.
   *
   * <p>Fourth.
   *
   * <pre>
   * code
   *
   * more
   * </pre>
   */
  int a;
}
"
    );
}

#[test]
fn paragraph_fixes_leave_well_formed_comments() {
    // The closing tag goes with the opening one, and so does a line that
    // had nothing else. What is left needs no further fix.
    let text = "\
class C {
  /**
   * <p>
   * First.
   * </p>
   *
   * <p>
   * Second.
   * </p>
   */
  int a;

  /**
   *
   * Starts after an empty line.
   */
  int b;
}
";
    let outcome = fixed("javadoc-paragraph", text);
    assert_eq!(
        outcome,
        "\
class C {
  /**
   * First.
   *
   * <p>
   * Second.
   * </p>
   */
  int a;

  /**
   *
   * Starts after an empty line.
   */
  int b;
}
"
    );
    // The empty first line is still reported, without a fix that the
    // rule would then object to.
    assert_eq!(lines("javadoc-paragraph", &outcome), [12]);
    assert_eq!(fixed("javadoc-paragraph", &outcome), outcome);
}

#[test]
fn javadoc_summaries() {
    let summary = |comment: &str| {
        let text = format!("class C {{\n  /** {comment} */\n  int a;\n}}\n");
        !lines("summary-javadoc", &text).is_empty()
    };
    assert!(!summary("Ends with a period."));
    assert!(!summary("First sentence. And more"));
    assert!(!summary("<p>Starts with a tag."));
    assert!(!summary("With <b>bold</b> in it."));
    assert!(!summary("{@inheritDoc}"));
    assert!(!summary("{@return the value}"));
    assert!(summary("No period"));
    assert!(summary("Version 1.2 is here"));
    assert!(summary("The period is <i>inside.</i>"));
    assert!(summary("{@code x}"));
    assert!(summary("@return the value"));
    assert!(summary("{@summary no period}"));
}

#[test]
fn malformed_javadoc_is_left_alone() {
    // A closing tag that closes nothing, and text that only looks like a tag.
    for comment in [
        "No period </p>",
        "No period, List<K, V>",
        "No period {@code x",
    ] {
        let text =
            format!("class C {{\n  /**\n   * {comment}\n   * @since 1\n   */\n  int a;\n}}\n");
        for rule in [
            "summary-javadoc",
            "require-empty-line-before-block-tag-group",
            "javadoc-paragraph",
        ] {
            assert_eq!(lines(rule, &text), [0u32; 0], "{rule}: {comment}");
        }
    }
    let text = "class C {\n  /**\n   * No period\n   * @since 1\n   */\n  int a;\n}\n";
    assert_eq!(lines("summary-javadoc", text), [2]);
    assert_eq!(
        lines("require-empty-line-before-block-tag-group", text),
        [4]
    );
    // Space before the `>` of a closing tag is allowed, even across a line
    // break, so these comments are read and their problems reported.
    for comment in ["No <b>period</b >", "No <b>period</b\n   * >"] {
        let text =
            format!("class C {{\n  /**\n   * {comment}\n   * @since 1\n   */\n  int a;\n}}\n");
        assert_eq!(lines("summary-javadoc", &text), [2], "{comment}");
    }
    // Anything else there is not.
    let text = "class C {\n  /**\n   * No <b>period</b x>\n   * @since 1\n   */\n  int a;\n}\n";
    assert_eq!(lines("summary-javadoc", text), [0u32; 0]);
}

#[test]
fn javadoc_tag_rules() {
    let text = "\
class C {
  /**
   * Does.
   * @return the value
   * continued
   * @param a
   * @since 1
   */
  int m(int a) { return a; }

  /** @deprecated use another */
  int n;
}
";
    assert_eq!(
        lines("require-empty-line-before-block-tag-group", text),
        [4, 11]
    );
    assert_eq!(lines("javadoc-tag-continuation-indentation", text), [5]);
    assert_eq!(lines("atclause-order", text), [6]);
    assert_eq!(lines("non-empty-atclause-description", text), [6]);
    assert_eq!(lines("single-line-javadoc", text), [11]);
    assert!(
        fixed("require-empty-line-before-block-tag-group", text)
            .contains("   * Does.\n   *\n   * @return the value\n")
    );
    let order = [(
        "tag-order",
        RawValue::List(vec!["@param".to_string(), "@return".to_string()]),
    )];
    assert_eq!(lines_with("atclause-order", &order, text), [6]);
    let fields = [("target", RawValue::List(vec!["field".to_string()]))];
    assert_eq!(lines_with("atclause-order", &fields, text), [0u32; 0]);
}

#[test]
fn comment_asterisks() {
    let text = "\
class C {
  /**
     no asterisk
    * out of line
   *no space
   */
  int a;

  /** Starts here
   * and goes on.
   */
  int b;

  /*
     plain
   */
  int c;
}
";
    assert_eq!(lines("javadoc-missing-leading-asterisk", text), [3]);
    assert_eq!(lines("javadoc-leading-asterisk-align", text), [4]);
    assert_eq!(
        lines("javadoc-missing-whitespace-after-asterisk", text),
        [5]
    );
    assert_eq!(lines("javadoc-content-location", text), [9]);
    assert_eq!(
        lines("multiline-comment-leading-asterisk-presence", text),
        [14]
    );
    assert!(fixed("javadoc-missing-leading-asterisk", text).contains("  /**\n   * no asterisk\n"));
    assert!(fixed("javadoc-missing-whitespace-after-asterisk", text).contains("   * no space\n"));
    let first = [("location", RawValue::Str("first-line".to_string()))];
    assert_eq!(lines_with("javadoc-content-location", &first, text), [2]);
}

// --- Other rules -------------------------------------------------------------------

#[test]
fn equals_avoid_null() {
    let text = "\
class C {
  String field;
  Object other;
  boolean m(String a, Object o) {
    Object a2 = a;
    return a.equals(\"x\")
        || field.equalsIgnoreCase(\"x\")
        || this.field.equals(\"x\" + a)
        || o.equals(\"x\")
        || other.equals(\"x\")
        || unknown.equals(\"x\")
        || a.trim().equals(\"x\")
        || \"x\".equals(a);
  }
}
";
    assert_eq!(lines("equals-avoid-null", text), [6, 7, 8]);
    let fixed = fixed("equals-avoid-null", text);
    assert!(fixed.contains("return \"x\".equals(a)\n"));
    assert!(fixed.contains("|| \"x\".equalsIgnoreCase(field)\n"));
    // A concatenation is not swapped: it may do more than name a string.
    assert!(fixed.contains("|| this.field.equals(\"x\" + a)\n"));
    let ignore = [("ignore-equals-ignore-case", RawValue::Bool(true))];
    assert_eq!(lines_with("equals-avoid-null", &ignore, text), [6, 8]);
}

#[test]
fn unnecessary_parentheses() {
    let text = "\
class C {
  int f;
  int m(int a, int b, boolean c) {
    int x = (a);
    x = (a + b);
    x = (a + b) * 2;
    boolean y = (a > b) && c;
    y = (c || y) && c;
    x = -(this.f);
    x = ((C) this).f;
    java.util.function.IntUnaryOperator op = (v) -> v;
    if (c) return(x);
    return (a) + 1;
  }
}
";
    assert_eq!(
        lines("unnecessary-parentheses", text),
        [4, 5, 7, 9, 11, 12, 13]
    );
    let fixed = fixed("unnecessary-parentheses", text);
    assert!(fixed.contains("int x = a;\n"));
    assert!(fixed.contains("x = a + b;\n"));
    assert!(fixed.contains("x = (a + b) * 2;\n"));
    assert!(fixed.contains("boolean y = a > b && c;\n"));
    assert!(fixed.contains("y = (c || y) && c;\n"));
    assert!(fixed.contains("x = -this.f;\n"));
    assert!(fixed.contains("op = v -> v;\n"));
    // Two words are not run together.
    assert!(fixed.contains("if (c) return x;\n"));
    assert!(fixed.contains("return a + 1;\n"));
    assert!(weavejig_syntax::parse(&fixed).is_ok());
}

#[test]
fn types_and_instantiation() {
    let text = "\
import java.util.*;
class C {
  HashMap<String, List<TreeSet<String>>> a;
  Map<String, String> b = new HashMap<>();
  public HashSet<String> m(TreeMap<String, String> p) { return null; }
  @Override public HashSet<String> n() { return null; }
  Object o = new Boolean(true);
  Object q = new ArrayList<String>();
}
";
    assert_eq!(lines("illegal-type", text), [3, 3, 5, 5]);
    let public = [(
        "member-modifiers",
        RawValue::List(vec!["public".to_string()]),
    )];
    assert_eq!(lines_with("illegal-type", &public, text), [5, 5]);
    // Nothing until classes are listed.
    assert_eq!(lines("illegal-instantiation", text), [0u32; 0]);
    let classes = [(
        "classes",
        RawValue::List(vec![
            "java.lang.Boolean".to_string(),
            "java.util.ArrayList".to_string(),
        ]),
    )];
    assert_eq!(lines_with("illegal-instantiation", &classes, text), [7, 8]);
}

#[test]
fn google_names() {
    let text = "\
class C {
  int ok; int mField; int foo_bar; int parseXML; int v1_2;
  static int Static_Is_Not_Checked;
  void ok() {}
  void parseXML() {}
  void fA() {}
  void foo_bar() {}
  void guava33_4_5() {}
  @Test void transfer_failsWhenEmpty() {}
  @Test void transfer_Fails() {}
  @Test void test_1() {}
  @Override public void Whatever_It_Is() {}
}
";
    assert_eq!(lines("google-method-name", text), [5, 6, 7, 10, 11]);
    // `parseXML` is fine for a field; `mField` and `foo_bar` are not.
    assert_eq!(lines("google-non-constant-field-name", text), [2, 2]);
}

#[test]
fn members_that_belong_together() {
    let text = "\
class C {
  void a() {}
  void b() {}
  void a(int x) {}
  C() {}
  int f;
  C(int x) {}
  void b(int x) {}
}
";
    assert_eq!(lines("overload-methods-declaration-order", text), [4, 8]);
    assert_eq!(lines("constructors-declaration-grouping", text), [7]);
}

#[test]
fn regular_expression_rules() {
    let text = "\
class C {
  // System.out in a comment
  void m() {
    System.out.println(1); // System.out again
    System.err.println(2);
  }
}
";
    let pattern = |rest: &[(&'static str, RawValue)]| {
        let mut options = vec![("format", RawValue::Str("System\\.out".to_string()))];
        options.extend(rest.iter().cloned());
        options
    };
    assert_eq!(
        lines_with("regexp-singleline-java", &pattern(&[]), text),
        [2, 4]
    );
    let code = pattern(&[("ignore-comments", RawValue::Bool(true))]);
    assert_eq!(lines_with("regexp-singleline-java", &code, text), [4]);
    let one = pattern(&[("maximum", RawValue::Int(1))]);
    assert_eq!(lines_with("regexp-singleline", &one, text), [4]);
    let three = pattern(&[("minimum", RawValue::Int(3))]);
    assert_eq!(lines_with("regexp-singleline", &three, text), [1, 2, 4]);
    let case = [
        ("format", RawValue::Str("SYSTEM".to_string())),
        ("ignore-case", RawValue::Bool(true)),
    ];
    assert_eq!(lines_with("regexp-singleline", &case, text), [2, 4, 5]);

    let tokens = [
        ("tokens", RawValue::List(vec!["int-literal".to_string()])),
        ("format", RawValue::Str("^2$".to_string())),
    ];
    assert_eq!(lines_with("illegal-token-text", &tokens, text), [5]);
}

#[test]
fn escaped_unicode() {
    let escape = |code: &str| format!("{}u{code}", BACKSLASH);
    let text = format!(
        "class C {{\n  String a = \"{}\";\n  String b = \"x{}\"; // tab\n  String c = \"plain\";\n}}\n",
        escape("00e9"),
        escape("0009"),
    );
    assert_eq!(lines("avoid-escaped-unicode-characters", &text), [2, 3]);
    let control = [("allow-escapes-for-control-characters", RawValue::Bool(true))];
    assert_eq!(
        lines_with("avoid-escaped-unicode-characters", &control, &text),
        [2]
    );
    let tail = [("allow-by-tail-comment", RawValue::Bool(true))];
    assert_eq!(
        lines_with("avoid-escaped-unicode-characters", &tail, &text),
        [2]
    );
    let all = [("allow-if-all-characters-escaped", RawValue::Bool(true))];
    assert_eq!(
        lines_with("avoid-escaped-unicode-characters", &all, &text),
        [3]
    );
}

/// Written this way so that this file has no Unicode escape of its own.
const BACKSLASH: char = '\\';

#[test]
fn naming_rules_by_visibility() {
    let text = "\
class C {
  public static final int pub_c = 1;
  private static final int priv_c = 1;
  public void Pub_m() {}
  void Pkg_m() {}
  @interface A { int Element(); }
}
";
    assert_eq!(lines("constant-name", text), [2, 3]);
    let no_private = [("apply-to-private", RawValue::Bool(false))];
    assert_eq!(lines_with("constant-name", &no_private, text), [2]);
    let no_public = [("apply-to-public", RawValue::Bool(false))];
    assert_eq!(lines_with("method-name", &no_public, text), [5]);
}

#[test]
fn statements_and_declarations_on_one_line() {
    let text = "\
class C {
  int a; int b;
  void m() {} void n() {}
  interface I { void a(); void b(); }
  enum E { X; int f; }
}
class D {} class F {}
";
    assert_eq!(lines("one-statement-per-line", text), [2, 4, 5, 7]);
    // A type on the line its owner's body opens is reported once, on the
    // line it starts, though a statement comes before it and it ends
    // lines later.
    let nested = "\
class A { int x; class B {} }
class G { class H {} }
class J { int x; class K {
} }
class L { class M {} class N {} }
";
    assert_eq!(lines("one-statement-per-line", nested), [1, 2, 3, 5, 5]);
}

#[test]
fn empty_blocks_with_a_comment() {
    let text = "class C {\n  void m(boolean c) {\n    if (c) { /* nothing to do */ }\n    while (c) {}\n  }\n}\n";
    assert_eq!(lines("empty-block", text), [3, 4]);
    let text_option = [("option", RawValue::Str("text".to_string()))];
    assert_eq!(lines_with("empty-block", &text_option, text), [4]);
}

#[test]
fn a_rule_can_have_several_instances() {
    let mut rules = RuleSet::from_selection(Some(&["todo-comment".to_string()]), &[]).unwrap();
    rules
        .add_instance(
            "todo-comment",
            vec![("format".to_string(), RawValue::Str("FIXME".to_string()))],
        )
        .unwrap();
    let text = "// TODO: one\n// FIXME two\nclass C {}\n";
    assert_eq!(lint(text, &rules).len(), 2);
    assert!(
        rules
            .add_instance(
                "todo-comment",
                vec![("nope".to_string(), RawValue::Bool(true))]
            )
            .is_err()
    );
    assert!(rules.add_instance("no-such-rule", Vec::new()).is_err());
}

#[test]
fn package_rules_use_the_directory() {
    let dir = std::env::temp_dir().join(format!("weavejig-package-{}", std::process::id()));
    let package = dir.join("com").join("example");
    std::fs::create_dir_all(&package).unwrap();
    for name in ["B.java", "A.java", "module-info.java"] {
        std::fs::write(package.join(name), "").unwrap();
    }
    let report = |rule: &str, file: &str, text: &str| {
        let rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
        lint(Source::new(text, Some(&package.join(file))), &rules).len()
    };
    // Reported once for the directory: in its first file.
    assert_eq!(
        report("javadoc-package", "A.java", "package com.example;"),
        1
    );
    assert_eq!(
        report("javadoc-package", "B.java", "package com.example;"),
        0
    );
    std::fs::write(package.join("package-info.java"), "").unwrap();
    assert_eq!(
        report("javadoc-package", "A.java", "package com.example;"),
        0
    );

    assert_eq!(
        report(
            "package-declaration",
            "A.java",
            "package com.example;\nclass A {}"
        ),
        0
    );
    assert_eq!(
        report(
            "package-declaration",
            "A.java",
            "package org.example;\nclass A {}"
        ),
        1
    );
    assert_eq!(report("package-declaration", "A.java", "class A {}"), 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unused_labels_are_removed_with_what_follows_them() {
    let text = "\
class C {
  void m() {
    a:
    for (;;) {
      b: while (f()) break;
      c: /* why */ while (f()) break;
      d: while (f()) break d;
    }
  }
}
";
    assert_eq!(
        fixed("unused-label", text),
        "\
class C {
  void m() {
    for (;;) {
      while (f()) break;
      c: /* why */ while (f()) break;
      d: while (f()) break d;
    }
  }
}
"
    );
}

/// The compiler of protocol buffers makes files of hundreds of classes
/// called `Builder`, each of which extends a `Builder` from elsewhere. A
/// rule that takes every `Builder` of the file for that one, and goes on
/// from each, does not come to an end.
#[test]
fn many_classes_of_one_name() {
    let message = |index: usize| {
        format!(
            "static final class M{index} extends Message implements Cloneable {{
               @Test public void test() {{ }}
               static final class Builder extends Message.Builder<Builder> implements Or, P {{
                 private int a;
                 @Test public void test() {{ a = 1; }}
                 public Builder clone() {{ return this; }}
                 public boolean equals(Object o) {{ return o == this; }}
                 public P isP(P p) {{ return p; }}
               }}
             }}"
        )
    };
    let messages: String = (0..40).map(message).collect();
    let text = format!("import org.junit.jupiter.api.Test; class Messages {{ {messages} }}");
    let all = RuleSet::new(&Selection {
        select: Some(vec!["all".to_string()]),
        ..Selection::default()
    });
    assert!(!lint(&*text, &all.unwrap()).is_empty());
}
