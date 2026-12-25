//! Behaviour of the rules about comparing, ordering and sharing that mirror
//! PMD's, where it depends on an option or is easy to get wrong.

use weavejig_linter::{RawValue, RuleSet, apply_fixes, lint};
use weavejig_syntax::LineIndex;

fn rules(rule: &str, options: &[(&str, RawValue)]) -> RuleSet {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    rules
}

/// Lints `text` with one rule and returns the 1-based lines it reports.
fn lines(rule: &str, text: &str) -> Vec<u32> {
    lines_with(rule, &[], text)
}

/// Lints `text` with one rule, after setting some of its options.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let index = LineIndex::new(text);
    lint(text, &rules(rule, options))
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

#[test]
fn comparisons_with_nan() {
    let text = "\
class C {
  boolean a(double d) { return d == Double.NaN; }
  boolean b(double d) { return (Float.NaN) >= d; }
  boolean c(double d) { return Double.isNaN(d); }
  double e(double d) { return d + Double.NaN; }
}
";
    assert_eq!(lines("comparison-with-nan", text), [2, 3]);
}

#[test]
fn comparable_without_equals() {
    let rule = "override-both-equals-and-hash-code-on-comparable";
    let text = "\
interface Ordered extends Comparable<Ordered> {}
class A implements Ordered {
  public int compareTo(Ordered other) { return 0; }
}
class B extends A {
  public int hashCode() { return 0; }
}
record R(int x) implements Comparable<R> {
  public int compareTo(R other) { return 0; }
}
record S(int x) implements Comparable<S> {
  public int compareTo(S other) { return 0; }
  public int hashCode() { return 0; }
}
";
    // Only where `compareTo` is, and a record brings the other two along.
    assert_eq!(lines(rule, text), [3, 13]);
}

#[test]
fn static_formatters() {
    let rule = "unsynchronized-static-formatter";
    let text = "\
import java.text.DateFormat;
class C {
  static final DateFormat SHARED = DateFormat.getInstance();
  final DateFormat own = DateFormat.getInstance();
  String a() { return SHARED.format(1) + own.format(1); }
  String b() { synchronized (SHARED) { return SHARED.format(1); } }
  String c() { synchronized (this) { return SHARED.format(1); } }
  static synchronized String d() { return SHARED.format(1); }
  String e(DateFormat SHARED) { return SHARED.format(1); }
}
";
    assert_eq!(lines(rule, text), [5, 7, 8]);
    let allowed = [("allow-method-level-synchronization", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &allowed, text), [5, 7]);
}

#[test]
fn modifiers_in_pmds_order() {
    let rule = "modifier-order-pmd";
    let text = "\
class C {
  static public int a;
  public @Deprecated int b;
  public @Nullable Object c;
  @Mark public Object d;
}
@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE) @interface Mark {}
";
    assert_eq!(lines(rule, text), [2, 3]);
    let place = |place: &str| [("type-annotations", RawValue::Str(place.to_string()))];
    assert_eq!(lines_with(rule, &place("on-decl"), text), [2, 3, 4]);
    assert_eq!(lines_with(rule, &place("on-type"), text), [2, 3, 5]);

    let diagnostics = lint(text, &rules(rule, &[]));
    let fixed = apply_fixes(text, &diagnostics).0;
    assert!(fixed.contains("  public static int a;\n  public @Deprecated int b;\n"));
}
