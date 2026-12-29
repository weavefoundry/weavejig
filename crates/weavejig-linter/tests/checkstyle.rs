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

#[test]
fn require_this() {
    let text = "class C {
  int a; final int b = 1; static int c;
  C(int a) { a = a + 1; }
  void m(int a) { a += 1; }
  void n(int a) { a = 1; }
  void o(int a) { a += 1; this.a = a; }
  int p(int a) { a += 1; return a; }
  static void q(int a) { a += 1; }
  void r(int b, int c) { b += 1; c += 1; }
}
";
    assert_eq!(lines("require-this", text), [3, 4]);
}

#[test]
fn require_this_everywhere() {
    let all = [("validate-only-overlapping", RawValue::Bool(false))];
    let text = "class C {
  int a; final int b = 1; static int c;
  void m() { a = b + c; n(); s(); inherited(); x.a = 1; }
  void n() { for (int a : c) { a++; } foo(a -> a, C::n); if (o instanceof D(var a)) { b(a); } }
  static void s() { int a = 1; new C().n(); }
  void n(int x) { new Object() { void m() { a = 1; } }; }
}
";
    assert_eq!(lines_with("require-this", &all, text), [3, 3, 3, 6]);
    let fields = [
        ("validate-only-overlapping", RawValue::Bool(false)),
        ("check-methods", RawValue::Bool(false)),
    ];
    assert_eq!(lines_with("require-this", &fields, text), [3, 3, 6]);
    // `this.b` is no constant, which `b` is, and may have to be.
    let fixed = fix_all(text, &rules_with("require-this", &all)).text;
    let line = fixed.lines().nth(2).unwrap();
    assert_eq!(
        line,
        "  void m() { this.a = b + c; this.n(); s(); inherited(); x.a = 1; }"
    );
}

#[test]
fn redundant_this() {
    let text = "class C {
  int a, b;
  C(int a) {
    this.a = a;
    this.b = 1;
    foo();
    this.b = 2;
  }
  void m() { this.a = 1; this.n(); }
  void n() { int a = 1; foo(); foo(this.a); }
}
";
    assert_eq!(lines("redundant-this", text), [7, 9]);
    let strict = [("allow-adjacent-to-required-this", RawValue::Bool(false))];
    assert_eq!(lines_with("redundant-this", &strict, text), [5, 7, 9]);
    let methods = [("check-methods", RawValue::Bool(true))];
    assert_eq!(lines_with("redundant-this", &methods, text), [7, 9, 9]);
}

#[test]
fn redundant_this_is_only_removed_where_the_name_stays_the_same() {
    let fields = "class C {
  int a = this.b;
  final int b;
  C() { this.b = 1; run(() -> this.b); }
  void m() { (this).b = 1; this . a = 1; this./* a */a = 1; }
  void n() { for (var x : this.xs) { this.a = this.b; } foo(); run(a -> this.a); }
}
";
    let fixed = fixed("redundant-this", fields);
    assert_eq!(
        fixed,
        "class C {
  int a = this.b;
  final int b;
  C() { b = 1; run(() -> this.b); }
  void m() { (this).b = 1; this . a = 1; /* a */a = 1; }
  void n() { for (var x : xs) { a = b; } foo(); run(a -> this.a); }
}
"
    );
}

#[test]
fn unused_private_field_checkstyle() {
    let text = "class C {
  private int a;
  private int b;
  private int c;
  private int d, e;
  private static final long serialVersionUID = 1;
  @java.io.Serial private int f;
  int g;
  void m(int c, Object x, C y) { b = 1; c = 2; x.d = 1; y.e = 1; }
}
";
    let rule = "unused-private-field-checkstyle";
    assert_eq!(lines(rule, text), [2, 4, 5]);
    let pattern = [("ignored-field-pattern", RawValue::Str("^[ac]$".into()))];
    assert_eq!(lines_with(rule, &pattern, text), [5, 6]);
    let annotations = [(
        "ignore-annotation-canonical-names",
        RawValue::List(Vec::new()),
    )];
    assert_eq!(lines_with(rule, &annotations, text), [2, 4, 5, 7]);
}

#[test]
fn unnecessary_fully_qualified_type() {
    let rule = "unnecessary-fully-qualified-type";
    let text = "import java.util.Map;
import java.sql.*;
class C extends a.Base {
  java.util.Map a;
  java.util.Date b;
  a.File c; b.File d;
  a.Path e; Path f;
  java.lang.Long g; Long h;
  java.util.Map.Entry i;
  Object j = a.Type.class;
  a.C k;
  Set<a.Item> l;
  Set<? extends a.Item> m;
}
";
    assert_eq!(lines(rule, text), [3, 4, 8, 12]);
}

#[test]
fn annotation_on_same_line() {
    let text = "class C {
  @A int a;
  @A
  @B
  int b;
  public @A // why
  int c;
  @A static
  int d;
  void m(@A
      int e) { }
}
";
    assert_eq!(lines("annotation-on-same-line", text), [3, 4, 6, 8]);
    let parameters = [("tokens", RawValue::List(vec!["parameter".into()]))];
    assert_eq!(
        lines_with("annotation-on-same-line", &parameters, text),
        [10]
    );
    assert_eq!(
        fixed("annotation-on-same-line", text),
        text.replace("@A\n  @B\n  int", "@A @B int")
    );
}

#[test]
fn type_body_padding() {
    let text = "class C {
  int a;
  class D {
    int b;
  }
}
class E { }
class F { int c; }
";
    assert_eq!(lines("type-body-padding", text), [1, 6, 8, 8]);
    let inner = [("skip-inner", RawValue::Bool(false))];
    assert_eq!(
        lines_with("type-body-padding", &inner, text),
        [1, 3, 5, 6, 8, 8]
    );
    let empty = [
        ("allow-empty", RawValue::Bool(false)),
        ("at-end-of-body", RawValue::Bool(false)),
    ];
    assert_eq!(lines_with("type-body-padding", &empty, text), [1, 7, 8]);
    assert_eq!(
        fixed("type-body-padding", "class C {\r\n  int a;\r\n}\r\n"),
        "class C {\r\n\r\n  int a;\r\n\r\n}\r\n"
    );
}

#[test]
fn illegal_symbol() {
    let text = "// a → b → c
class C { String s = \"✅\"; } // \\u2192
/* a
  ✅ */
";
    assert_eq!(lines("illegal-symbol", text), [1, 3]);
    let strings = [
        ("tokens", RawValue::List(vec!["string-literal".into()])),
        ("symbol-codes", RawValue::List(vec!["U+2705".into()])),
    ];
    assert_eq!(lines_with("illegal-symbol", &strings, text), [2]);
}

#[test]
fn line_ending() {
    let text = "class C {\r\n  int a;\r  int b;\n}\n";
    assert_eq!(lines("line-ending", text), [1, 2]);
    assert_eq!(
        fixed("line-ending", text),
        "class C {\n  int a;\n  int b;\n}\n"
    );
    let crlf = [("line-ending", RawValue::Str("crlf".into()))];
    assert_eq!(lines_with("line-ending", &crlf, text), [2, 3, 4]);
}

#[test]
fn javadoc_param_order() {
    let text = "class C {
  /**
   * @param b b
   * @param a a
   * @param x x
   * @param <T> t
   */
  <T> void m(int a, int b) { }
  /**
   * @param y y
   * @param x x
   */
  record R(int x, int y) {
    /**
     * @param x x
     * @param y y
     */
    R { }
  }
}
";
    assert_eq!(lines("javadoc-param-order", text), [4, 6, 11]);
}

#[test]
fn javadoc_throws_order() {
    let text = "class C {
  /**
   * @throws B b
   * @exception A a
   * @throws a.B b
   * @throws C c
   */
  void m() { }
}
";
    assert_eq!(lines("javadoc-throws-order", text), [4, 6]);
}

/// The numbers of the `@see` tags that are reported, counted from 1.
fn misplaced(tags: &[&str]) -> Vec<u32> {
    let tags: String = tags
        .iter()
        .map(|tag| format!("   * @see {tag}\n"))
        .collect();
    let text = format!("class C {{\n  /**\n{tags}   */\n  void m() {{ }}\n}}\n");
    let lines = lines("javadoc-see-tag-order", &text);
    lines.into_iter().map(|line| line - 2).collect()
}

#[test]
fn javadoc_see_tag_order() {
    let ordered = [
        "#field", "#C(int)", "#m()", "A", "A#field", "A#A()", "A#m()", "p.A", "p.A#m()", "p.q",
    ];
    assert_eq!(misplaced(&ordered), []);
    let last_first: Vec<&str> = ordered.into_iter().rev().collect();
    assert_eq!(misplaced(&last_first), [2, 3, 4, 5, 6, 7, 8, 9, 10]);
    // What is no reference is not in the way.
    let others = ["A", "\"A book\"", "<a href=\"x\">y</a>", "A.b", "A", "#f"];
    assert_eq!(misplaced(&others), [6]);
    // Overloads stay together, the shortest first.
    assert_eq!(misplaced(&["#a(int)", "#a()", "#b()", "#a(int)"]), [2, 4]);
    assert_eq!(misplaced(&["A#a()", "B#a()", "A#a()"]), []);
}

#[test]
fn javadoc_no_error_in_throws_tag() {
    let text = "class C {
  /**
   * @throws AssertionError a
   * @throws java.lang.LinkageError b
   * @throws ErrorReport c
   * @exception OtherError d
   */
  void m() {
    if (x) { throw new LinkageError(); }
    run(() -> { throw new OtherError(); });
  }
}
";
    assert_eq!(lines("javadoc-no-error-in-throws-tag", text), [3, 6]);
}

#[test]
fn inappropriate_javadoc_block_tags() {
    let text = "/** @return a\n * @author b */
package p;
/** @return a\n * @author b */
class C {
  /** @return a\n * @author b */
  int c;
  /** @return a\n * @author b */
  int m() { }
}
";
    let on = |what: &str| lines(&format!("inappropriate-javadoc-block-tags-on-{what}"), text);
    assert_eq!(on("package"), [3]);
    assert_eq!(on("type"), [6]);
    assert_eq!(on("field"), [9, 9]);
}

#[test]
fn write_tag() {
    let text = "/** a */
class A { }
/** @since 1 */
class B {
  /** b */
  void m() { }
}
class C { }
";
    assert_eq!(lines("write-tag", text), []);
    let since = ("tag", RawValue::Str("@since".into()));
    assert_eq!(
        lines_with("write-tag", std::slice::from_ref(&since), text),
        [2]
    );
    let methods = [
        since.clone(),
        ("tokens", RawValue::List(vec!["method".into()])),
    ];
    assert_eq!(lines_with("write-tag", &methods, text), [6]);
    let format = [since, ("tag-format", RawValue::Str(r"^\d+\.\d+$".into()))];
    assert_eq!(lines_with("write-tag", &format, text), [2, 3]);
}

#[test]
fn illegal_block_tag() {
    let text = "/** @author */
class A { }
/** @author me */
class B {
  /** @author you */
  void m() { }
}
";
    assert_eq!(lines("illegal-block-tag", text), []);
    let author = ("tag", RawValue::Str("@author".into()));
    assert_eq!(
        lines_with("illegal-block-tag", std::slice::from_ref(&author), text),
        [3, 5]
    );
    let methods = [
        author.clone(),
        ("tokens", RawValue::List(vec!["method".into()])),
    ];
    assert_eq!(lines_with("illegal-block-tag", &methods, text), [5]);
    let pattern = [author, ("tag-text-pattern", RawValue::Str("^me".into()))];
    assert_eq!(lines_with("illegal-block-tag", &pattern, text), [1, 5]);
}

#[test]
fn javadoc_end_comment_delimiter() {
    let id = "javadoc-end-comment-delimiter";
    let text = "/** a **/
class A {
  /**
   * b
   ***/
  int b;
  /***/
  int c;
  /** ** d */
  int d;
  /* e **/
  int e;
}
";
    assert_eq!(lines(id, text), [1, 5, 7]);
    let expected = text.replace("a **/", "a */").replace("   ***/", "   */");
    assert_eq!(fixed(id, text), expected);
}

#[test]
fn javadoc_regexp() {
    let text = "/** Text\n * more {@code Code}. */
class A {
  /** text */
  int a;
  /***/
  int b;
}
";
    assert_eq!(lines("javadoc-regexp", text), [6]);
    let with = |format: &str, option| {
        let format = ("format", RawValue::Str(format.into()));
        lines_with(
            "javadoc-regexp",
            &[format, (option, RawValue::Bool(true))],
            text,
        )
    };
    assert_eq!(with("text", "ignore-case"), [1, 4]);
    assert_eq!(with("text", "ignore-markup"), [4]);
    assert_eq!(with("Text  more  Code", "ignore-markup"), [1]);
    assert_eq!(with(r"\n \* more \{@code", "ignore-case"), [1]);
}

#[test]
fn javadoc_link_first_occurrence() {
    let id = "javadoc-link-first-occurrence";
    let text = "import java.util.List;
class A {
  /**
   * {@link List} and {@linkplain List lists}
   * {@link java.util.List} {@link List#add}
   * {@link #a} {@link A#a}
   * {@link #a} {@code {@link #a}}
   * {@return {@link B}}
   * @see B {@link B}
   */
  int a;
  /** {@link List} */
  int b;
}
";
    assert_eq!(lines(id, text), [4, 5, 7, 9]);
}

#[test]
fn javadoc_link_well_known_api() {
    let id = "javadoc-link-well-known-api";
    let text = "/**
 * {@link String} {@linkplain java.lang.Class classes}
 * {@link java.lang.Iterable<T>}
 * {@link String#length()} {@link java.lang.ref} {@link Object}
 */
class A { }
";
    assert_eq!(lines(id, text), [2, 2, 3]);
    let expected = text
        .replace("{@link String}", "{@code String}")
        .replace("{@link java.lang.Iterable<T>}", "{@code Iterable<T>}");
    assert_eq!(fixed(id, text), expected);
    let names = (
        "well-known-simple-names",
        RawValue::List(vec!["Object".into()]),
    );
    let packages = ("well-known-qualified-packages", RawValue::List(vec![]));
    assert_eq!(lines_with(id, &[names, packages], text), [4]);
}

#[test]
fn prefer_code_or_snippet_javadoc_inline_tag() {
    let id = "prefer-code-or-snippet-javadoc-inline-tag";
    let text = "/**
 * <code>a()</code> <code>a &lt; b</code>
 * <pre>
 * {@code a}
 * </pre>
 * <code>{</code> <CODE>a</CODE> {@code <code>a</code>}
 * <pre>
 * /*
 * * a
 * </pre>
 * {@link A <code>b</code>}
 * <pre><code>a</code></pre>
 */
class A { }
";
    assert_eq!(lines(id, text), [2, 2, 3, 11, 12]);
    let expected = text
        .replace("* <code>a()</code>", "* {@code a()}")
        .replace("{@link A <code>b</code>}", "{@link A {@code b}}");
    assert_eq!(fixed(id, text), expected);
}

#[test]
fn prefer_literal_javadoc_inline_tag() {
    let text = "/**
 * a &lt; b &nbsp; c
 * <code>a &lt; b</code> {@code &lt;}
 * <pre>
 * a &lt; b
 * </pre>
 * <a href=\"a&amp;b\">a</a>
 * {@link A a &amp; b}
 * {@link A <code>a &amp; b</code>}
 * @see \"a &amp; b\"
 * @return a &gt; b
 */
class A { }
";
    assert_eq!(lines("prefer-literal-javadoc-inline-tag", text), [2, 8, 11]);
}

#[test]
fn javadoc_utilizing_trailing_space() {
    let id = "javadoc-utilizing-trailing-space";
    let limit = ("line-limit", RawValue::Int(30));
    let report = |text: &str| {
        let text = format!("/**\n{text}\n */\nclass A {{ }}\n");
        lines_with(id, std::slice::from_ref(&limit), &text)
    };
    // The next line fits, exactly or not at all.
    assert_eq!(report(" * a line that stops\n * so soon"), [2]);
    assert_eq!(report(" * a line that stops\n * too sooner"), []);
    assert_eq!(report(" * a line that stops.\n * soon"), []);
    // Only the first of several short lines.
    assert_eq!(report(" * a\n * b\n * c\n * d."), [2]);
    // Tags keep their lines.
    for next in ["", "@return b", "{@code b}", "<p>b", "http://b"] {
        assert_eq!(report(&format!(" * a\n * {next}")), [], "{next}");
    }
    assert_eq!(report(" * <p>a\n * b"), []);
    assert_eq!(report(" * @param a\n *     b"), []);
    assert_eq!(report(" * @param a b\n *     c"), [2]);
    assert_eq!(report(" * {@code <!--}.\n * a\n * b"), [3]);
    // Lines that are too long, unless they cannot be broken.
    assert_eq!(report(" * a line with one character more"), [2]);
    assert_eq!(report(" * http://example.com/and/much/more"), []);
    assert_eq!(report(" * {@link SomeClassWithALongName}"), []);
    assert_eq!(report(" * {@link SomeClassWithALongName} a"), [2]);
    assert_eq!(
        report(" * <pre>\n * a line with one character more\n * </pre>"),
        []
    );

    let words = ("validate-only-joinable-lines", RawValue::Bool(false));
    let text = "/**\n * a line that stops\n * too sooner\n */\nclass A { }\n";
    assert_eq!(lines_with(id, &[limit, words], text), [2]);
}

#[test]
fn exception_throw_should_use_context() {
    let id = "exception-throw-should-use-context";
    let catch = |members: &str, block: &str| {
        lines(
            id,
            &format!("class A {{\n{members}\ntry {{ }} catch (E e) {{ {block} }}\n}}\n}}\n"),
        )
    };
    // What is at hand has to be given, by name.
    assert_eq!(catch("void m(int a) {", "throw new E(\"a\", e);"), [3]);
    assert_eq!(catch("void m(int a) {", "throw new E(x(a), e);"), []);
    assert_eq!(catch("int a; void m() {", "throw new E(e);"), [3]);
    assert_eq!(catch("void m() { int a;", "throw new E(e);"), [3]);
    // Nothing is.
    assert_eq!(catch("void m() {", "throw new E(e);"), []);
    assert_eq!(catch("int a; static void m() {", "throw new E(e);"), []);
    assert_eq!(catch("void n(int a) { } void m() {", "throw new E(e);"), []);
    // The caught exception hides what else has its name.
    assert_eq!(catch("int e; void m() {", "throw new E(e);"), [3]);
    // The block's own variables are as good as what they are made from.
    let own = "int b = 1; throw new E(b);";
    assert_eq!(catch("void m(int a) {", own), [3]);
    let made = "int b = a + 1; int c = b; throw new E(c);";
    assert_eq!(catch("void m(int a) {", made), []);
    // Only `throw new` in the block itself.
    assert_eq!(catch("void m(int a) {", "throw e;"), []);
    let lambda = "run(() -> { throw new E(); });";
    assert_eq!(catch("void m(int a) {", lambda), []);
}

#[test]
fn class_header_wrap_openjdk() {
    let id = "class-header-wrap-openjdk";
    let long = "x".repeat(70);
    let report = |header: &str| lines(id, &format!("{} {{ }}\n", header.replace("LONG", &long)));
    // It fits on one line.
    assert_eq!(report("class A\n    extends B"), [1]);
    assert_eq!(report("record A(int a,\n    int b)"), [1]);
    assert_eq!(report("class A extends B\n"), []);
    // It does not.
    assert_eq!(report("class A\n    extends LONG\n    implements C"), []);
    assert_eq!(report("class A extends LONG\n    implements C"), []);
    assert_eq!(report("class A\n    extends LONG implements C"), [2]);
    assert_eq!(report("class A implements LONG,\n    C"), [1]);
    assert_eq!(report("class A extends B<LONG,\n    C>"), []);
}

#[test]
fn class_header_width() {
    let report = |name: usize| {
        let text = format!("class {}\n    extends B {{ }}\n", "x".repeat(name));
        lines("class-header-wrap-openjdk", &text)
    };
    // `class …`, ` extends B` and ` {` are 80 columns with a name of 62.
    assert_eq!(report(62), [1]);
    assert_eq!(report(63), []);
}

#[test]
fn openjdk_method_parameter_alignment() {
    let report = |method: &str| {
        let text = format!("class A {{\n    {method} {{ }}\n}}\n");
        lines("openjdk-method-parameter-alignment", &text)
    };
    assert_eq!(report("void m(int a, int b)"), []);
    assert_eq!(report("void m(int a,\n           int b)"), []);
    assert_eq!(
        report("void m(int a, int b,\n            int c, int d)"),
        []
    );
    // Aligned, but not one to a line.
    assert_eq!(report("void m(int a, int b,\n           int c)"), [2]);
    // Neither.
    assert_eq!(report("void m(int a,\n        int b)"), [2]);
}

#[test]
fn openjdk_method_throws_alignment() {
    let report = |rest: &str| {
        let text = format!("class A {{\n    void m(int a,\n           int b){rest} {{ }}\n}}\n");
        lines("openjdk-method-throws-alignment", &text)
    };
    assert_eq!(report(" throws E"), [3]);
    let at = |indent: usize| report(&format!("\n{}throws E", " ".repeat(indent)));
    // Eight more than the method, or than the line before.
    assert_eq!(at(12), []);
    assert_eq!(at(19), []);
    assert_eq!(at(11), [4]);
    let one_line = "class A {\n    void m(int a) throws E { }\n}\n";
    assert_eq!(lines("openjdk-method-throws-alignment", one_line), []);
}

#[test]
fn openjdk_annotation_location() {
    let id = "openjdk-annotation-location";
    let report = |member: &str| lines(id, &format!("class A {{\n{member}\n}}\n"));
    assert_eq!(report("@A int a;"), []);
    assert_eq!(report("@A @B\nint a;"), []);
    assert_eq!(report("@A\n@B\nint a;"), []);
    assert_eq!(report("@A void m() {\n}"), [2]);
    assert_eq!(report("@A\n@B int a;"), [3]);
    assert_eq!(report("@A @B\n@C\nint a;"), [4]);
}

#[test]
fn annotated_declaration_visibility() {
    let id = "annotated-declaration-visibility";
    let text = "import com.google.common.annotations.*;
class A {
  @VisibleForTesting public int a;
  @VisibleForTesting int b;
  @VisibleForTesting private void m() { }
  @Other public int c;
  interface I {
    @VisibleForTesting void m();
  }
}
";
    assert_eq!(lines(id, text), [3, 5, 8]);
    let visibility = (
        "visibility",
        RawValue::List(vec!["public".into(), "private".into()]),
    );
    assert_eq!(lines_with(id, &[visibility], text), [4]);
    assert_eq!(lines(id, &text.replace("import com", "import org")), []);

    // What needs no import is known as well, unless one says otherwise.
    let text = "package a.b;
class A {
  @Deprecated public int a;
  @Mine public int b;
  @Other public int c;
}
";
    let annotations = (
        "annotations",
        RawValue::List(vec!["java.lang.Deprecated".into(), "a.b.Mine".into()]),
    );
    let lines = |text: &str| lines_with(id, std::slice::from_ref(&annotations), text);
    assert_eq!(lines(text), [3, 4]);
    let imported = text.replace("class A", "import x.Deprecated; class A");
    assert_eq!(lines(&imported), [4]);
}

#[test]
fn redundant_modifier_compact_source() {
    let id = "redundant-modifier-compact-source";
    let text = "private static final int A = 1;
public static final void main() { }
class B {
  private static final int A = 1;
}
";
    let expected = "final int A = 1;
void main() { }
class B {
  private static final int A = 1;
}
";
    assert_eq!(lines(id, text), [1, 1, 2, 2, 2]);
    assert_eq!(fixed(id, text), expected);
}

#[test]
fn static_members_that_nested_types_of_a_compact_source_file_use() {
    // A record has no object of the class around it.
    let id = "redundant-modifier-compact-source";
    for used in ["MAX", "max()"] {
        let text = format!(
            "private static final int MAX = 1;
static int max() {{ return MAX; }}
record P(int x) {{
  boolean ok() {{ return x < {used}; }}
}}
void main() {{ }}
"
        );
        assert_eq!(lines(id, &text), [1, 1, 2]);
        assert_eq!(fixed(id, &text), text.replace("private ", ""));
    }
}

#[test]
fn block_comment_end_position() {
    let id = "block-comment-end-position";
    let text = "/** One line. */
class A {
  /** Text.
   * more */
  int a;
  /**
   * Text **/
  int b;
  /**
   * **bold***/
  int c;
}
";
    let expected = "/** One line. */
class A {
  /** Text.
   * more
   */
  int a;
  /**
   * Text
   */
  int b;
  /**
   * **bold**
   */
  int c;
}
";
    assert_eq!(lines(id, text), [4, 7, 10]);
    assert_eq!(fixed(id, text), expected);
    let alone = ("strategy", RawValue::Str("alone".into()));
    assert_eq!(lines_with(id, &[alone], text), [1, 4, 7, 10]);
}

#[test]
fn empty_line_wrapping_in_block() {
    let id = "empty-line-wrapping-in-block";
    let text = "class A {
  int a;


}
class B {
}
class C { }
";
    let expected = "class A {

  int a;

}
class B {

}
class C { }
";
    assert_eq!(lines(id, text), [1, 5, 6, 7, 8, 8]);
    assert_eq!(fixed(id, text), expected);
    let none = |option| (option, RawValue::Str("no_empty_line".into()));
    let both = [none("top-separator"), none("bottom-separator")];
    assert_eq!(lines_with(id, &both, expected), [1, 5, 6, 8]);
}

#[test]
fn module_directive_order() {
    let id = "module-directive-order";
    let text = "module m {
  requires a;

  requires b;
  exports c;

  requires d;

  uses e;

  opens f;
}
";
    assert_eq!(lines(id, text), [4, 5, 7, 11]);
    let expected = "module m {
  requires a;
  requires b;

  exports c;

  requires d;

  uses e;

  opens f;
}
";
    assert_eq!(fixed(id, text), expected);
    let order = (
        "order",
        RawValue::List(vec!["uses".into(), "opens".into(), "exports".into()]),
    );
    assert_eq!(lines_with(id, &[order], text), [9]);
}

#[test]
fn module_imports() {
    let text = "import module b;
import module a;
import java.util.List;
import module c;
class A { }
";
    assert_eq!(lines("avoid-module-import", text), [1, 2, 4]);
    let options = [
        ("max-allowed-module-imports", RawValue::Int(1)),
        ("excludes", RawValue::List(vec!["c".into()])),
    ];
    assert_eq!(lines_with("avoid-module-import", &options, text), [2]);

    let id = "module-import-order";
    assert_eq!(lines(id, text), [2, 4]);
    let last = ("option", RawValue::Str("bottom".into()));
    assert_eq!(lines_with(id, &[last], text), [1, 2, 2]);
    // The blank line is asked for once all are on the right side.
    let separated = ("separated", RawValue::Bool(true));
    let text = "import module a;\nimport java.util.List;\nclass A { }\n";
    assert_eq!(lines_with(id, &[separated], text), [2]);
}

#[test]
fn whitespace_after_annotations_and_slashes() {
    let id = "whitespace-after";
    let tokens = |name: &str| ("tokens", RawValue::List(vec![name.into()]));
    // The first annotation of a type or a constant, and none of those that
    // are among modifiers.
    let text = "class A {
  @A()int a;
  List<@A()String> b;
  List<@A() @B()String> c;
  enum E { @A()X }
}
";
    assert_eq!(lines_with(id, &[tokens("annotations")], text), [3, 5]);
    let text = "class A { //
  int a; //a
  int b; // b
  /// c
  ///d
  ////////
}
";
    let slashes = tokens("single-line-comment");
    assert_eq!(lines_with(id, &[slashes], text), [2, 5]);
}

#[test]
fn indentation_of_the_paren_of_a_method_without_a_body() {
    let method = |rest: &str| {
        format!("abstract class A {{\n    void m(\n        int a\n      ){rest}\n}}\n")
    };
    assert_eq!(lines("indentation", &method(";")), []);
    assert_eq!(lines("indentation", &method(" {\n    }")), [4]);
}
