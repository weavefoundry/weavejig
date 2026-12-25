//! The opt-in rules that mirror the rest of Checkstyle's checks: what each
//! reports, what its options change, and what its fix makes of the code.
//! How they compare with Checkstyle itself is measured on
//! `corpus/smoke/lint/checkstyle`.

use weavejig_linter::{RawValue, RuleSet, fix_all, lint};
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
    let index = LineIndex::new(text);
    lint(text, &rules_with(rule, options))
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect()
}

fn lines(rule: &str, text: &str) -> Vec<u32> {
    lines_with(rule, &[], text)
}

fn fixed(rule: &str, text: &str) -> String {
    fix_all(text, &rules_with(rule, &[])).text
}

/// `body` as the body of a method, starting on line 3.
fn method(body: &str) -> String {
    format!("class C {{\n  void m() {{\n{body}\n  }}\n}}\n")
}

#[test]
fn use_enhanced_switch() {
    let falls = method("switch (k) { case 1: a(); case 2: b(); }");
    assert_eq!(lines("use-enhanced-switch", &falls), []);
    let breaks = method("switch (k) { case 1: a(); break; case 2: b(); }");
    assert_eq!(lines("use-enhanced-switch", &breaks), [3]);
    let endless = method("switch (k) { case 1: for (;;) { a(); } case 2: b(); }");
    assert_eq!(lines("use-enhanced-switch", &endless), [3]);
    // A loop that is left goes on to the next `case`; one whose label is
    // outside does not.
    let left = method("switch (k) { case 1: for (;;) { a(); break; } case 2: b(); }");
    assert_eq!(lines("use-enhanced-switch", &left), []);
    let out = method("x: while (y) switch (k) { case 1: for (;;) { break x; } case 2: b(); }");
    assert_eq!(lines("use-enhanced-switch", &out), [3]);
    let arrows = method("switch (k) { case 1 -> a(); default -> b(); }");
    assert_eq!(lines("use-enhanced-switch", &arrows), []);
}

#[test]
fn when_should_be_used() {
    let text = method(
        "switch (o) {
  case A a -> { if (a.b()) { c(); } }
  case B b -> { if (b.b()) { c(); } else { d(); } }
  case D d -> { if (d.b()) { c(); } d(); }
  default -> { if (e) { c(); } }
}",
    );
    assert_eq!(lines("when-should-be-used", &text), [4]);
}

#[test]
fn missing_null_case_in_switch() {
    let text = method(
        "switch (s) { case \"a\" -> b(); default -> c(); }
switch (s) { case \"a\" -> b(); case null, default -> c(); }
switch (s) { case 1 -> b(); default -> c(); }
switch (s) { case A a -> b(); default -> c(); }",
    );
    assert_eq!(lines("missing-null-case-in-switch", &text), [3, 6]);
}

#[test]
fn unnecessary_null_check_with_instance_of() {
    let rule = "unnecessary-null-check-with-instance-of";
    let text = method(
        "b = x != null && x instanceof A;
b = a && x instanceof A && null != x;
b = x != null && x.a() && x instanceof A;
b = x != null || x instanceof A;
b = y != null && x instanceof A;",
    );
    assert_eq!(lines(rule, &text), [3, 4, 5]);
    // `x.a()` needs the test before it.
    assert_eq!(
        fixed(rule, &text),
        method(
            "b = x instanceof A;
b = a && x instanceof A;
b = x != null && x.a() && x instanceof A;
b = x != null || x instanceof A;
b = y != null && x instanceof A;"
        )
    );
}

#[test]
fn unnecessary_type_arguments_with_record_pattern() {
    let rule = "unnecessary-type-arguments-with-record-pattern";
    let text = method(
        "b = x instanceof Box<A>(var a);
b = x instanceof Box(var a);
b = x instanceof Box<?>(var a);
b = x instanceof Outer.Box<A>(var a);
b = x instanceof Box<A> a;",
    );
    assert_eq!(lines(rule, &text), [3]);
}

#[test]
fn final_pattern_variable() {
    let rule = "final-pattern-variable";
    let text = method(
        "if (x instanceof A a) { a.b(); }
if (x instanceof A c) { c = null; }
if (x instanceof final A d) { d.b(); }
if (x instanceof A e) { e++; }
if (x instanceof P(A f, var g)) { }",
    );
    assert_eq!(lines(rule, &text), [3, 6, 7, 7]);
    // Checkstyle does not count `++` as an assignment, but the compiler
    // does.
    let after = fixed(rule, &text);
    assert!(after.contains("instanceof final A a"), "{after}");
    assert!(after.contains("instanceof A e"), "{after}");
    assert!(after.contains("P(final A f, final var g)"), "{after}");
}

#[test]
fn unnecessary_permits_clause() {
    let rule = "unnecessary-permits-clause";
    let text = "sealed interface S permits A, B {}
record A() implements S {}
record B() implements S {}
sealed interface T permits A, Elsewhere {}
sealed interface U permits A {}
";
    assert_eq!(lines(rule, text), [1, 5]);
    // `A` does not implement `U`, so that one does not compile, and the
    // fix is left to someone who knows what was meant.
    assert_eq!(
        fixed(rule, text),
        text.replacen("S permits A, B {", "S {", 1)
    );
}

#[test]
fn expression_over_block_lambda() {
    let rule = "expression-over-block-lambda";
    let text = "class C {
  Runnable a = () -> { b(); };
  Supplier<Integer> c = () -> { return 1; };
  Runnable d = () -> { b(); /* c */ };
  Runnable e = () -> { b(); b(); };
  Runnable f = () -> {
    b();
  };
  Object g = h(() -> { b(); }, () -> { return 1; });
}
";
    assert_eq!(lines(rule, text), [2, 3, 4, 9, 9]);
    // `h(() -> b())` could be another `h`.
    assert_eq!(
        fixed(rule, text),
        text.replacen("{ b(); }", "b()", 1)
            .replace("{ return 1; }", "1")
    );
}

#[test]
fn unused_try_resource_should_be_unnamed() {
    let text = method(
        "try (var a = b()) { c(); }
try (var a = b()) { c(a); }
try (var a = b(); var d = e(a)) { c(d); }
try (var _ = b()) { c(); }
try (var a = b()) { this.a(); } finally { c(a); }",
    );
    assert_eq!(
        lines("unused-try-resource-should-be-unnamed", &text),
        [3, 7]
    );
}

#[test]
fn no_cause_get_message_in_exception_constructor() {
    let text = method(
        "try { a(); } catch (E e) { throw new E(\"b\" + e.getMessage(), e); }
try { a(); } catch (E e) { throw new F(\"b\" + e.getMessage(), e); }
try { a(); } catch (E | F e) { throw new F(e.getMessage()); }
try { a(); } catch (E e) { throw new E(\"b\", e); }",
    );
    assert_eq!(
        lines("no-cause-get-message-in-exception-constructor", &text),
        [3, 5]
    );
}

#[test]
fn missing_override_on_record_accessor() {
    let rule = "missing-override-on-record-accessor";
    let text = "record R(int a, int b, int c) {
  public int a() { return a; }
  /** Doc. */
  @Override
  public int b() { return b; }
  public int c(int d) { return c; }
}
";
    assert_eq!(lines(rule, text), [2]);
    assert_eq!(
        fixed(rule, text),
        text.replacen("  public int a", "  @Override\n  public int a", 1)
    );
}

#[test]
fn numerical_character_case() {
    let rule = "numerical-prefixes-infixes-suffixes-character-case";
    let text = "class C {
  int a = 0XABC;
  double b = 1E3D;
  float c = 0x1FP2F;
  long d = 0xABCDEFL;
  int e = 0b1;
}
";
    assert_eq!(lines(rule, text), [2, 3, 4]);
    let after = fixed(rule, text);
    assert!(after.contains("0xABC;"), "{after}");
    assert!(after.contains("1e3d;"), "{after}");
    assert!(after.contains("0x1Fp2f;"), "{after}");
}

#[test]
fn variable_declaration_usage_distance() {
    let rule = "variable-declaration-usage-distance";
    let text = method(
        "int near = 1; b(); b(); b(near);
int far = 1; b(); b(); b(); b(far);
final int last = 1; b(); b(); b(); b(last);
int set = 1; c.d(); c.e(); c.f(); c.g(set);
int unlike = 1; c.d(); b(); c.f(); c.g(unlike);
int first = 1; int second = 2; int third = 3; b(third); b(first);
int in = 1; b(); b(); if (x) { b(); b(in); }",
    );
    // A run of calls on one object, up to the one the variable is for,
    // does not count, and neither do other declarations.
    assert_eq!(lines(rule, &text), [4, 7]);
    let with = |option, value| lines_with(rule, &[(option, value)], &text);
    assert_eq!(with("allowed-distance", RawValue::Int(4)), []);
    assert_eq!(with("ignore-final", RawValue::Bool(false)), [4, 5, 7]);
    assert_eq!(
        with("ignore-variable-pattern", RawValue::Str("^f".to_string())),
        [7]
    );
    assert_eq!(
        with("validate-between-scopes", RawValue::Bool(true)),
        [4, 7, 9]
    );
}
