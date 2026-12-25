//! Rules that follow PMD where an older rule follows Checkstyle: their
//! options, and where the two draw the line differently.

use weavejig_linter::{RawValue, RuleSet, lint};
use weavejig_syntax::LineIndex;

/// Lints `text` with one rule, after setting some of its options, and
/// returns the 1-based lines it reports.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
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

#[test]
fn assignment_in_operand() {
    let text = "\
class C {
  void m(int i, int x, int[] a) {
    if ((x = i) > 0) {}
    while (i-- > 0) {}
    do {} while (++i < 3);
    for (int k = 0; (x = k) < 3; k++) {}
    switch (x = i) { default: }
    a[i++] = 1;
    i++;
    x = i;
  }
}
";
    let rule = "assignment-in-operand";
    assert_eq!(lines(rule, text), [3, 4, 5, 6, 7, 8]);
    let yes = RawValue::Bool(true);
    assert_eq!(
        lines_with(rule, &[("allow-if", yes.clone())], text),
        [4, 5, 6, 7, 8]
    );
    assert_eq!(
        lines_with(rule, &[("allow-while", yes.clone())], text),
        [3, 5, 6, 7, 8]
    );
    assert_eq!(
        lines_with(rule, &[("allow-do-while", yes.clone())], text),
        [3, 4, 6, 7, 8]
    );
    assert_eq!(
        lines_with(rule, &[("allow-for", yes.clone())], text),
        [3, 4, 5, 7, 8]
    );
    assert_eq!(
        lines_with(rule, &[("allow-switch", yes.clone())], text),
        [3, 4, 5, 6, 8]
    );
    assert_eq!(
        lines_with(rule, &[("allow-increment-decrement", yes)], text),
        [3, 6, 7]
    );
}

#[test]
fn useless_parentheses() {
    let text = "\
class C {
  boolean m(int a, int b, int c, boolean p) {
    int n = (a);
    n = (a + b) & c;
    n = (-a);
    n = p ? (a + b) : c;
    boolean r = (a == b) != (b == c);
    n = (a - b) - c;
    n = a - (b - c);
    return ((p));
  }
}
";
    let rule = "useless-parentheses";
    assert_eq!(lines(rule, text), [3, 8, 10]);
    let no = RawValue::Bool(false);
    assert_eq!(
        lines_with(rule, &[("ignore-clarifying", no.clone())], text),
        [3, 4, 5, 6, 8, 10]
    );
    assert_eq!(
        lines_with(rule, &[("ignore-balancing", no)], text),
        [3, 7, 8, 10]
    );
}

#[test]
fn star_imports_allowed_from() {
    let text = "\
import static org.junit.jupiter.api.Assertions.*;
import static java.lang.Math.*;
import java.util.*;
import java.util.concurrent.*;
";
    let rule = "avoid-star-import";
    assert_eq!(lines(rule, text), [1, 2, 3, 4]);
    assert_eq!(
        lines_with(
            rule,
            &[(
                "allow-static-imports-from",
                list(&["org.junit.jupiter.api"])
            )],
            text
        ),
        [2, 3, 4]
    );
    // A package allows its subpackages, but not packages that merely start
    // with its name.
    assert_eq!(
        lines_with(
            rule,
            &[("allow-type-imports-from", list(&["java.util"]))],
            text
        ),
        [1, 2]
    );
    assert_eq!(
        lines_with(
            rule,
            &[("allow-type-imports-from", list(&["java.ut"]))],
            text
        ),
        [1, 2, 3, 4]
    );
}

#[test]
fn excessive_parameter_list() {
    let text = "\
class C {
  void three(int a, int b, int c) {}
  C(int a, int b, int c) {}
  private C(int a, int b, int c, int d) {}
  void two(int a, int b) {}
}
";
    let rule = "excessive-parameter-list";
    assert!(lines(rule, text).is_empty());
    // A private constructor may take as many as it likes.
    assert_eq!(
        lines_with(rule, &[("minimum", RawValue::Int(3))], text),
        [2, 3]
    );
}

#[test]
fn simplify_boolean_returns_needs_no_new_parentheses() {
    let text = "\
class C {
  boolean f;
  boolean a(int x) {
    if (x > 0) {
      return true;
    }
    return f;
  }
  boolean b(int x) {
    if (x > 0) {
      return false;
    }
    return f || x < -3;
  }
  boolean c(int x, Boolean boxed) {
    if (x > 0) {
      return boxed;
    }
    return false;
  }
}
";
    // `b` would need `!(x > 0) && (f || x < -3)`; in `c`, `boxed` may be
    // null, and is only unboxed where the `if` lets it be.
    assert_eq!(lines("simplify-boolean-returns", text), [4]);
}

#[test]
fn non_exhaustive_switch_knows_what_it_can_cover() {
    let text = "\
class C {
  enum E { A, B }
  void m(E e, int i, Other o) {
    switch (e) { case A: break; }
    switch (e) { case A: break; case B: break; }
    switch (i) { case 1: break; }
    switch (o) { case X: break; }
    switch (i) { case 1: break; default: break; }
  }
  static final String X = String.valueOf(1);
  void n(String s, Integer i, Thread.State state) {
    switch (s) { case X: break; }
    switch (i) { case Y: break; }
    switch (state) { case NEW: break; }
  }
}
";
    // The enums of the JDK are known as well, and a string or a number has
    // more values than a `switch` can name.
    assert_eq!(lines("non-exhaustive-switch", text), [4, 6, 12, 13, 14]);
}

#[test]
fn unnecessary_modifier() {
    let text = "\
interface I {
  public void a();
  void b();
  static enum E { A; private E() {} final void m() {} }
}
final class F {
  final void m() {}
  @SafeVarargs final void v(Object... o) {}
}
";
    assert_eq!(lines("unnecessary-modifier", text), [2, 4, 4, 4, 7]);
}

#[test]
fn empty_control_statement() {
    let rule = "empty-control-statement";
    let text = "\
class C {
  void m(boolean b, Iterable<?> it) {
    if (b) ;
    while (b) {
      // waiting
    }
    for (Object unused : it) {}
    {}
  }
}
";
    assert_eq!(lines(rule, text), [3, 4, 8]);
    let commented = [("allow-commented-blocks", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &commented, text), [3, 8]);
    // Checkstyle's rule reports neither the lone `;` nor the lone block,
    // and does report the loop over `unused`.
    assert_eq!(lines("empty-block", text), [4, 7]);
    // A name that only starts with `ignored` or `unused` says as much.
    let named = "\
class C {
  void m(Iterable<String> names, AutoCloseable c) throws Exception {
    for (String ignoredName : names) {}
    for (String name : names) {}
    try (AutoCloseable unusedLock = c) {}
    try (AutoCloseable lock = c) {}
  }
}
";
    assert_eq!(lines(rule, named), [4, 6]);
}

#[test]
fn one_declaration_per_line() {
    let rule = "one-declaration-per-line";
    let text = "\
class C {
  int a, b;
  int c; int d;
  int e,
      f;
  @Deprecated
  int g, h;
  void m() {
    for (int k = 0, l = 0; k < l; k++) {}
  }
}
";
    assert_eq!(lines(rule, text), [2, 7]);
    let strict = [("strict-mode", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &strict, text), [2, 4, 7]);
    // Checkstyle's rule reports two declarations on a line instead, and
    // starts at the annotation.
    assert_eq!(lines("multiple-variable-declarations", text), [2, 3, 4, 6]);
}

#[test]
fn uncommented_empty_constructor_skips_implicit_ones() {
    let text = "\
class C {
  enum E { A; E() {} }
  record R(int a) { R {} }
  record S(int a) { S(String s) {} }
  C() {}
}
";
    assert_eq!(lines("uncommented-empty-constructor", text), [4, 5]);
}
