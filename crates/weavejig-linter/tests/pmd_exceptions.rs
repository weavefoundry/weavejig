//! Behaviour of the rules about exceptions that mirror PMD's, where it
//! depends on an option or on what the file's imports say.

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
    lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

#[test]
fn generic_exceptions_are_the_listed_ones() {
    let text = "\
class C {
  void m() {
    try {
      f();
    } catch (IllegalStateException | Exception e) {
      g();
    } catch (Error e) {
      g();
    }
  }
}
";
    let rule = "avoid-catching-generic-exception";
    assert_eq!(lines(rule, text), [5, 7]);
    let only_error = RawValue::List(vec!["java.lang.Error".to_string()]);
    assert_eq!(
        lines_with(
            rule,
            &[("types-that-should-not-be-caught", only_error)],
            text
        ),
        [7]
    );
    let own = RawValue::List(vec!["java.lang.IllegalStateException".to_string()]);
    assert_eq!(
        lines_with(rule, &[("types-that-should-not-be-caught", own)], text),
        [5]
    );
}

#[test]
fn a_class_of_the_file_is_not_the_jdk_class_of_its_name() {
    // `Exception` here is the file's own class, which says more than
    // `java.lang.Exception` does.
    let text = "\
class C {
  static class Exception extends RuntimeException {}
  void m() {
    try {
      f();
    } catch (Exception e) {
      throw new Exception();
    }
  }
}
";
    assert!(lines("avoid-catching-generic-exception", text).is_empty());
    assert!(lines("avoid-throwing-raw-exception-types", text).is_empty());
}

#[test]
fn throws_exception_is_allowed_where_a_test_framework_calls() {
    let rule = "signature-declare-throws-exception";
    let junit4 = "\
import org.junit.Before;
import org.junit.Test;
public class C {
  @Test public void a() throws Exception {}
  @Before public void b() throws Exception {}
  @Override public String toString() throws Exception { return null; }
  public void testC() throws Exception {}
  C() throws Exception {}
}
";
    assert_eq!(lines(rule, junit4), [7, 8]);
    // Imported with a wildcard, `Test` could be anything.
    let wildcard = "\
import org.junit.*;
public class C {
  @Test public void a() throws Exception {}
}
";
    assert_eq!(lines(rule, wildcard), [3]);
    let jupiter = "\
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
class C {
  @Test void a() throws Exception {}
  @ParameterizedTest void b(int i) throws Exception {}
  @AfterAll static void c() throws Exception {}
  void d() throws Exception {}
}
";
    assert_eq!(lines(rule, jupiter), [8]);
}

#[test]
fn throws_exception_in_a_junit_3_class() {
    let rule = "signature-declare-throws-exception";
    let text = "\
import junit.framework.TestCase;
public class C extends TestCase {
  public void testA() throws Exception {}
  protected void setUp() throws Exception {}
  public void tearDown() throws Exception {}
  void testNotPublic() throws Exception {}
  public void helper() throws Exception {}
  C() throws Exception {}
  static class Inner extends TestCase {
    public void testB() throws Exception {}
  }
}
abstract class Base extends TestCase {
  public void testD() throws Exception {}
}
class Sub extends Base {
  public void testE() throws Exception {}
}
";
    assert_eq!(lines(rule, text), [6, 7, 8, 10, 14]);
    // With the option, whatever a JUnit 3 class declares is allowed; a
    // nested or abstract class is not one.
    assert_eq!(
        lines_with(
            rule,
            &[("ignore-junit-completely", RawValue::Bool(true))],
            text
        ),
        [10, 14]
    );
}

#[test]
fn rethrowing_is_fine_before_a_wider_catch() {
    let rule = "avoid-rethrowing-exception";
    let text = "\
class C {
  void m() {
    try {
      f();
    } catch (IllegalStateException e) {
      throw e;
    } catch (RuntimeException e) {
      g();
    }
    try {
      f();
    } catch (IllegalStateException e) {
      // nothing else
      throw e;
    } catch (IllegalArgumentException e) {
      g();
    }
  }
}
";
    assert_eq!(lines(rule, text), [12]);
}

#[test]
fn a_thrown_variable_may_hold_a_null_pointer_exception() {
    let rule = "avoid-throwing-null-pointer-exception";
    let text = "\
class C {
  RuntimeException field;
  void m(int i) {
    RuntimeException a = new NullPointerException();
    RuntimeException b = new IllegalStateException();
    RuntimeException c;
    c = new NullPointerException(\"c\");
    field = new NullPointerException();
    if (i == 1) throw a;
    if (i == 2) throw b;
    if (i == 3) throw c;
    if (i == 4) throw field;
    throw new java.lang.NullPointerException();
  }
}
";
    assert_eq!(lines(rule, text), [9, 11, 12, 13]);
}

/// PMD reports the last three too, though each passes the caught
/// exception on.
#[test]
fn what_holds_the_caught_exception_preserves_it() {
    let text = "\
class C {
  void m(RuntimeException given) {
    try {
      f();
    } catch (Exception e) {
      if (a) throw new IllegalStateException(e.getMessage());
      if (b) throw given;
      if (e instanceof RuntimeException re) throw re;
      if (c) throw d ? new A(e) : new B(\"b\", e);
      given.initCause(e);
    }
    try {
      f();
    } catch (Exception e) {
      given.addSuppressed(e);
      throw given;
    }
  }
}
";
    // Where in the block the exception is given does not matter, as for
    // PMD.
    assert_eq!(lines("preserve-stack-trace", text), [6]);
}
