//! Behaviour of the metrics rules, for PMD and for Checkstyle: one case for
//! each option that changes what a rule reports, and the counting that is
//! easy to get wrong.

use weavejig_linter::{RawValue, RuleSet, lint};
use weavejig_syntax::LineIndex;

/// Lints `text` with one rule and returns the 1-based lines it reports.
fn lines(rule: &str, text: &str) -> Vec<u32> {
    lines_with(rule, &[], text)
}

/// Lints `text` with one rule, after setting some of its options.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    let index = LineIndex::new(text);
    let mut found: Vec<u32> = lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect();
    found.sort_unstable();
    found
}

/// The messages one rule gives for `text`, with some options set.
fn messages_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<String> {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    lint(text, &rules).into_iter().map(|d| d.message).collect()
}

fn int(value: i64) -> RawValue {
    RawValue::Int(value)
}

fn list(items: &[&str]) -> RawValue {
    RawValue::List(items.iter().map(|item| item.to_string()).collect())
}

// --- PMD ------------------------------------------------------------------------

const BRANCHY: &str = "\
class C {
  int a(int x) {
    if (x > 0 && x < 9) {
      assert x != 3;
      return 1;
    }
    return 0;
  }
  int b(int x) {
    return x;
  }
}
";

#[test]
fn cyclomatic_complexity_pmd_levels_and_options() {
    let rule = "cyclomatic-complexity-pmd";
    // `a` is 3: the method, the `if` and the `&&`; `b` is 1.
    assert_eq!(
        lines_with(rule, &[("method-report-level", int(3))], BRANCHY),
        [2]
    );
    assert_eq!(
        lines_with(rule, &[("method-report-level", int(4))], BRANCHY),
        Vec::<u32>::new()
    );
    assert_eq!(
        lines_with(
            rule,
            &[
                ("method-report-level", int(4)),
                ("cyclo-options", list(&["considerAssert"]))
            ],
            BRANCHY
        ),
        [2]
    );
    assert_eq!(
        lines_with(
            rule,
            &[
                ("method-report-level", int(3)),
                ("cyclo-options", list(&["ignore-boolean-paths"]))
            ],
            BRANCHY
        ),
        Vec::<u32>::new()
    );
    // The class totals 4.
    assert_eq!(
        lines_with(
            rule,
            &[
                ("class-report-level", int(4)),
                ("method-report-level", int(99))
            ],
            BRANCHY
        ),
        [1]
    );
    assert_eq!(
        lines_with(
            rule,
            &[
                ("class-report-level", int(5)),
                ("method-report-level", int(99))
            ],
            BRANCHY
        ),
        Vec::<u32>::new()
    );
}

#[test]
fn npath_complexity_pmd_report_level() {
    let rule = "npath-complexity-pmd";
    let text = "\
class C {
  void m(boolean a, boolean b) {
    if (a) {}
    if (b) {}
    while (a) {
      if (b) { break; }
    }
  }
}
";
    // Two `if` make 4 paths, and the loop with an `if` in it 3 more ways.
    assert_eq!(lines_with(rule, &[("report-level", int(12))], text), [2]);
    assert_eq!(
        lines_with(rule, &[("report-level", int(13))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn cognitive_complexity_counts_nesting_and_else_if_chains() {
    let rule = "cognitive-complexity";
    let text = "\
class C {
  int m(int x, boolean a, boolean b) {
    if (x > 1) {
      return 1;
    } else if (x > 0) {
      return 2;
    } else {
      if (a && b || a) {
        return 3;
      }
    }
    return m(x - 1, a, b);
  }
}
";
    // if 1, else if 1, else 1, the nested if 1 + 2 (PMD nests what follows
    // an `else if` one level deeper), two sequences of operators 2, and
    // the call to itself 1.
    assert_eq!(lines_with(rule, &[("report-level", int(9))], text), [2]);
    assert_eq!(
        lines_with(rule, &[("report-level", int(10))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn ncss_count_levels_and_imports() {
    let rule = "ncss-count";
    let text = "\
package p;
import java.util.List;
class C {
  int f;
  void m() {
    int a = 1;
    if (a > 0) { a++; } else { a--; }
    try { a++; } catch (RuntimeException e) { a--; } finally { a = 0; }
  }
}
";
    // The method counts itself, the variable, the `if`, two statements and
    // the `else`, three statements, the `catch` and the `finally`, but not
    // the `try`: 11.
    assert_eq!(
        lines_with(rule, &[("method-report-level", int(11))], text),
        [5]
    );
    assert_eq!(
        lines_with(rule, &[("method-report-level", int(12))], text),
        Vec::<u32>::new()
    );
    // The class: itself, the field and the method, 13; with the `package`
    // and the `import`, 15.
    let class = [
        ("method-report-level", int(99)),
        ("class-report-level", int(13)),
    ];
    assert_eq!(lines_with(rule, &class, text), [3]);
    let with_imports = [
        ("method-report-level", int(99)),
        ("class-report-level", int(15)),
        ("ncss-options", list(&["countImports"])),
    ];
    assert_eq!(lines_with(rule, &with_imports, text), [3]);
    assert_eq!(
        lines_with(rule, &with_imports[..2], text),
        Vec::<u32>::new()
    );
}

#[test]
fn too_many_methods_skips_accessors() {
    let rule = "too-many-methods";
    let text = "\
class C {
  int x;
  void a() {}
  int getX() { return x; }
  void setX(int x) { this.x = x; }
  boolean isX() { return x > 0; }
  int getTwice() { int y = x * 2; return y; }
}
";
    assert_eq!(lines_with(rule, &[("maxmethods", int(1))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("maxmethods", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn import_counts() {
    let text = "\
import static java.lang.Math.abs;
import static java.lang.Math.max;
import java.util.List;
class C {}
";
    let rule = "too-many-static-imports";
    assert_eq!(
        lines_with(rule, &[("maximum-static-imports", int(1))], text),
        [1]
    );
    assert_eq!(
        lines_with(rule, &[("maximum-static-imports", int(2))], text),
        Vec::<u32>::new()
    );
    let rule = "excessive-imports";
    assert_eq!(lines_with(rule, &[("minimum", int(3))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("minimum", int(4))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn excessive_public_count_counts_declarations_not_constants() {
    let rule = "excessive-public-count";
    let text = "\
class C {
  public static final int K = 1;
  public int a, b;
  public C() {}
  public void m() {}
  public class Inner {}
  void hidden() {}
}
";
    assert_eq!(lines_with(rule, &[("minimum", int(4))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("minimum", int(5))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn too_many_fields_skips_static_and_final() {
    let rule = "too-many-fields";
    let text = "\
class C {
  int a, b, c;
  int d;
  static int e;
  final int f = 1;
}
";
    assert_eq!(lines_with(rule, &[("maxfields", int(1))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("maxfields", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn avoid_deeply_nested_if_stmts_reports_the_level_reached() {
    let rule = "avoid-deeply-nested-if-stmts";
    let text = "\
class C {
  void m(boolean a) {
    if (a) {
      if (a) {
        if (a) {}
      } else if (a) {
        if (a) {}
      }
    }
  }
}
";
    assert_eq!(lines(rule, text), [5, 7]);
    assert_eq!(lines_with(rule, &[("problem-depth", int(2))], text), [4]);
}

// --- Checkstyle -----------------------------------------------------------------

#[test]
fn cyclomatic_complexity_options() {
    let rule = "cyclomatic-complexity";
    let text = "\
class C {
  int m(int x, boolean a) {
    switch (x) {
      case 1: return 1;
      case 2: return 2;
      default: return a && x > 3 ? 3 : 4;
    }
  }
}
";
    // 1 + 2 cases + `&&` + `?:` = 5. Counted as one decision, the switch
    // and all in it count 1, and the method 2.
    assert_eq!(lines_with(rule, &[("max", int(4))], text), [2]);
    assert_eq!(
        lines_with(rule, &[("max", int(5))], text),
        Vec::<u32>::new()
    );
    let single = |max| {
        [
            ("max", int(max)),
            (
                "switch-block-as-single-decision-point",
                RawValue::Bool(true),
            ),
        ]
    };
    assert_eq!(lines_with(rule, &single(1), text), [2]);
    assert_eq!(lines_with(rule, &single(2), text), Vec::<u32>::new());
    // Counting only cases and `&&`: 4.
    let tokens = |max| [("max", int(max)), ("tokens", list(&["case", "and"]))];
    assert_eq!(lines_with(rule, &tokens(3), text), [2]);
    assert_eq!(lines_with(rule, &tokens(4), text), Vec::<u32>::new());
}

#[test]
fn npath_complexity_max() {
    let rule = "npath-complexity";
    let text = "\
class C {
  void m(boolean a, boolean b) {
    if (a) {}
    if (b) {}
  }
}
";
    assert_eq!(lines_with(rule, &[("max", int(3))], text), [2]);
    assert_eq!(
        lines_with(rule, &[("max", int(4))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn java_ncss_limits() {
    let rule = "java-ncss";
    let text = "\
import java.util.List;
class C {
  int f;
  void m() {
    int a = 1;
    assert a > 0;
  }
}
record R(int a) {
  R {
    a++;
  }
}
";
    let all = |method: i64, class: i64, record: i64, file: i64| {
        lines_with(
            rule,
            &[
                ("method-maximum", int(method)),
                ("class-maximum", int(class)),
                ("record-maximum", int(record)),
                ("file-maximum", int(file)),
            ],
            text,
        )
    };
    // `m` is 2 (Checkstyle does not count `assert`), the compact
    // constructor 2, `C` 4, `R` 3 and the file 8.
    assert_eq!(all(1, 99, 99, 99), [4, 10]);
    assert_eq!(all(2, 99, 99, 99), Vec::<u32>::new());
    assert_eq!(all(99, 3, 99, 99), [2]);
    assert_eq!(all(99, 99, 2, 99), [9]);
    assert_eq!(all(99, 99, 99, 7), [1]);
    assert_eq!(all(99, 4, 3, 8), Vec::<u32>::new());
}

#[test]
fn boolean_expression_complexity_options() {
    let rule = "boolean-expression-complexity";
    let text = "\
class C {
  void m(boolean a, boolean b, int i) {
    boolean x = a && b || a & b;
    flags(i | 1 | 2);
  }
  void flags(int f) {}
  public boolean equals(Object o) {
    return a() && a() && a() && a();
  }
  boolean a() { return true; }
}
";
    assert_eq!(lines_with(rule, &[("max", int(2))], text), [3]);
    assert_eq!(
        lines_with(rule, &[("max", int(3))], text),
        Vec::<u32>::new()
    );
    // Only `&&` and `||`: two.
    let tokens = [("max", int(1)), ("tokens", list(&["land", "lor"]))];
    assert_eq!(lines_with(rule, &tokens, text), [3]);
    // The flags passed to `flags` count one: the outer `|` is not counted.
    assert_eq!(lines_with(rule, &[("max", int(0))], text), [3, 4]);
}

#[test]
fn nesting_depths() {
    let text = "\
class C {
  void m(boolean a) {
    if (a) {
      if (a) {
        if (a) {}
      } else {
        if (a) {}
      }
    }
    for (;;) { for (;;) { for (;;) {} } }
    try { try { try {} finally {} } finally {} } finally {}
  }
}
";
    // The `if` that is all of an `else` block continues the `if` before.
    assert_eq!(lines("nested-if-depth", text), [5]);
    assert_eq!(
        lines_with("nested-if-depth", &[("max", int(0))], text),
        [4, 5]
    );
    assert_eq!(lines("nested-for-depth", text), [10]);
    assert_eq!(
        lines_with("nested-for-depth", &[("max", int(0))], text),
        [10, 10]
    );
    assert_eq!(lines("nested-try-depth", text), [11]);
    assert_eq!(
        lines_with("nested-try-depth", &[("max", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn return_count_options() {
    let rule = "return-count";
    let text = "\
class C {
  int m(int x) {
    if (x > 0) { return 1; }
    if (x < 0) { return -1; }
    return 0;
  }
  void v(int x) {
    if (x > 0) { return; }
    return;
  }
  public boolean equals(Object o) {
    if (o == this) { return true; }
    if (o == null) { return false; }
    return false;
  }
}
";
    assert_eq!(lines(rule, text), [2, 7]);
    assert_eq!(lines_with(rule, &[("max", int(3))], text), [7]);
    assert_eq!(lines_with(rule, &[("max-for-void", int(2))], text), [2]);
    assert_eq!(
        lines_with(rule, &[("format", RawValue::Str("^$".into()))], text),
        [2, 7, 11]
    );
    assert_eq!(
        lines_with(rule, &[("tokens", list(&["constructor"]))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn throws_count_options() {
    let rule = "throws-count";
    let text = "\
class C {
  void a() throws E1, E2 {}
  private void b() throws E1, E2 {}
  @Override public void c() throws E1, E2 {}
}
";
    assert_eq!(lines_with(rule, &[("max", int(1))], text), [2]);
    let private = [
        ("max", int(1)),
        ("ignore-private-methods", RawValue::Bool(false)),
    ];
    assert_eq!(lines_with(rule, &private, text), [2, 3]);
    assert_eq!(
        lines_with(rule, &[("max", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn record_component_number_options() {
    let rule = "record-component-number";
    let text = "\
class C {
  public record A(int a, int b) {}
  private record B(int a, int b) {}
}
";
    assert_eq!(lines_with(rule, &[("max", int(1))], text), [2, 3]);
    let public = [("max", int(1)), ("access-modifiers", list(&["public"]))];
    assert_eq!(lines_with(rule, &public, text), [2]);
    assert_eq!(
        lines_with(rule, &[("max", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn outer_type_number_max() {
    let rule = "outer-type-number";
    let text = "\
// A comment first.
package p;
class A {}
class B {}
";
    assert_eq!(lines(rule, text), [2]);
    assert_eq!(
        lines_with(rule, &[("max", int(2))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn executable_statement_count_options() {
    let rule = "executable-statement-count";
    let text = "\
class C {
  void m() {
    int a = 1;
    a++;
    Runnable r = () -> {
      a();
      a();
    };
  }
  void a() {}
}
";
    // Checkstyle counts half the parts of each block: `m` has 3 and the
    // lambda 2, counted apart.
    assert_eq!(lines_with(rule, &[("max", int(1))], text), [2, 5]);
    assert_eq!(lines_with(rule, &[("max", int(2))], text), [2]);
    let lambdas = [("max", int(1)), ("tokens", list(&["lambda"]))];
    assert_eq!(lines_with(rule, &lambdas, text), [5]);
    // Tokens are named as other rules name declarations.
    let methods = [("max", int(1)), ("tokens", list(&["method"]))];
    assert_eq!(lines_with(rule, &methods, text), [2]);
}

#[test]
fn method_count_options() {
    let rule = "method-count";
    let text = "\
class C {
  public void a() {}
  protected void b() {}
  void c() {}
  private void d() {}
  private void e() {}
}
";
    for option in ["max-public", "max-protected", "max-package"] {
        assert_eq!(lines_with(rule, &[(option, int(0))], text), [1], "{option}");
    }
    assert_eq!(lines_with(rule, &[("max-private", int(1))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("max-private", int(2))], text),
        Vec::<u32>::new()
    );
    assert_eq!(lines_with(rule, &[("max-total", int(4))], text), [1]);
    assert_eq!(
        lines_with(rule, &[("max-total", int(5))], text),
        Vec::<u32>::new()
    );
    let messages = messages_with(
        rule,
        &[("max-total", int(4)), ("max-private", int(1))],
        text,
    );
    assert_eq!(messages.len(), 1);
}

#[test]
fn lengths_of_anonymous_classes_and_lambdas() {
    let text = "\
class C {
  Object o = new Object(
      ) {
    int x;
  };
  Runnable r = () ->
      System.out.println();
  Runnable s = () -> {
    System.out.println();
  };
}
";
    // Counted from the brace of the body, not from `new`.
    assert_eq!(
        lines_with("anon-inner-length", &[("max", int(2))], text),
        [2]
    );
    assert_eq!(
        lines_with("anon-inner-length", &[("max", int(3))], text),
        Vec::<u32>::new()
    );
    // Counted from the start of the body, not from the arrow: the first
    // lambda is one line long, the second three.
    assert_eq!(
        lines_with("lambda-body-length", &[("max", int(1))], text),
        [8]
    );
    assert_eq!(
        lines_with("lambda-body-length", &[("max", int(3))], text),
        Vec::<u32>::new()
    );
}

#[test]
fn class_coupling_options() {
    let text = "\
import java.util.concurrent.Semaphore;
class C {
  Object a = new Semaphore(1);
  Object b = new Widget();
  Object c = new java.util.Date();
  Runnable d = Gadget::new;
  Object e = new C();
  Object f = new StringBuilder();
  java.util.function.Supplier<Part> g;
}
";
    // Four classes are created (the class itself and `StringBuilder` do not
    // count), and two more named.
    for (rule, count) in [
        ("class-data-abstraction-coupling", 4),
        ("class-fan-out-complexity", 6),
    ] {
        assert_eq!(
            lines_with(rule, &[("max", int(count - 1))], text),
            [2],
            "{rule}"
        );
        assert_eq!(
            lines_with(rule, &[("max", int(count))], text),
            Vec::<u32>::new(),
            "{rule}"
        );
        let classes = [
            ("max", int(count - 1)),
            // The list replaces the default one, which must be repeated.
            (
                "excluded-classes",
                list(&["Widget", "StringBuilder", "Object", "Runnable"]),
            ),
        ];
        assert_eq!(
            lines_with(rule, &classes, text),
            Vec::<u32>::new(),
            "{rule}"
        );
        let packages = [
            ("max", int(count - 1)),
            ("excluded-packages", list(&["java.util.concurrent"])),
        ];
        assert_eq!(
            lines_with(rule, &packages, text),
            Vec::<u32>::new(),
            "{rule}"
        );
        let patterns = [
            ("max", int(count - 1)),
            ("exclude-classes-regexps", list(&["^G"])),
        ];
        assert_eq!(
            lines_with(rule, &patterns, text),
            Vec::<u32>::new(),
            "{rule}"
        );
    }
}
