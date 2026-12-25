//! Behaviour of the rules about unit tests that mirror PMD's, where it
//! depends on an option or is easy to get wrong.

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

const JUPITER: &str = "\
import org.junit.jupiter.api.Assertions;
import org.junit.jupiter.api.Test;

class ParserTest {
  @Test
  public void parses() {
    Assertions.assertEquals(1, 1);
    Assertions.assertEquals(2, 2);
    Runnable later = () -> Assertions.assertEquals(3, 3);
  }

  @Test
  private void hidden() {}

  @Test
  void checksInALambda() {
    Runnable later = () -> Assertions.assertNotNull(this);
  }

  void helper() {}

  public void testForgotten() {}
}
";

#[test]
fn assertions_counted() {
    // Those in a lambda do not count toward too many...
    assert_eq!(lines("unit-test-contains-too-many-asserts", JUPITER), [6]);
    let max = [("maximum-asserts", RawValue::Int(2))];
    assert_eq!(
        lines_with("unit-test-contains-too-many-asserts", &max, JUPITER),
        Vec::<u32>::new()
    );
    // ...but do toward one. A private test is not a test.
    assert_eq!(
        lines("unit-test-should-include-assert", JUPITER),
        Vec::<u32>::new()
    );
}

#[test]
fn jupiter_access() {
    assert_eq!(
        lines("junit-jupiter-test-should-be-package-private", JUPITER),
        [6]
    );
    assert_eq!(
        lines("junit-jupiter-test-no-private-modifier", JUPITER),
        [13]
    );
}

#[test]
fn methods_that_look_like_tests() {
    assert_eq!(lines("detached-test-case", JUPITER), [20, 22]);
    assert_eq!(lines("unit-test-should-use-test-annotation", JUPITER), [22]);
    let pattern = [("test-class-pattern", RawValue::Str("Spec".to_string()))];
    assert_eq!(
        lines_with("unit-test-should-use-test-annotation", &pattern, JUPITER),
        Vec::<u32>::new()
    );
}

#[test]
fn unresolved_test_annotations() {
    // `@Test` that the file does not import is not known for a test.
    let text = "\
class LexerTest {
  @Test
  void lexes() {}
}
";
    assert_eq!(lines("test-class-without-test-cases", text), [1]);
    assert_eq!(
        lines("unit-test-should-include-assert", text),
        Vec::<u32>::new()
    );
}

#[test]
fn junit3_tests() {
    let text = "\
import junit.framework.TestCase;

public class LexerTest extends TestCase {
  public static junit.framework.Test suite() { return null; }
  public void testLexes() { assertTrue(true); }
  public void testNothing() {}

  public static class NestedTest extends TestCase {
    public void testIgnored() {}
  }
}
";
    // JUnit 3 tests are those of a top-level class.
    assert_eq!(lines("unit-test-should-include-assert", text), [6]);
    assert_eq!(lines("junit-suites-should-use-suite-annotation", text), [4]);
    assert_eq!(lines("test-class-without-test-cases", text), [8]);
    // An assertion called without its class is not known for one.
    assert_eq!(
        lines("unnecessary-boolean-assertion", text),
        Vec::<u32>::new()
    );
}

#[test]
fn junit4_in_a_jupiter_codebase() {
    let text = "\
import org.junit.Before;
import org.junit.Test;

class OldTest {
  @Before public void setUp() {}
  @Test public void old() {
    try {
      Integer.parseInt(\"x\");
      org.junit.Assert.fail();
    } catch (NumberFormatException e) {
    }
  }
}
";
    assert_eq!(lines("wrong-test-annotation", text), [5, 6]);
    assert_eq!(lines("junit-use-expected", text), [7]);
}

#[test]
fn lifecycle_methods_need_annotations() {
    let text = "\
import org.junit.jupiter.api.*;
class C {
  @Test void test() {}
  void setUp() {}
  void setUp(TestInfo info) {}
  @AfterEach void tearDown() {}
}
class Helper {
  void setUp() {}
  void tearDown() {}
}
";
    assert_eq!(lines("unit-test-should-use-before-annotation", text), [4]);
    assert_eq!(lines("unit-test-should-use-after-annotation", text), []);
}

#[test]
fn test_case_methods_are_found_by_name() {
    let text = "\
import junit.framework.TestCase;
class C extends TestCase {
  protected void setup() {}
  protected void tearDown() {}
  public static void suite() {}
}
class D extends TestCase {
  static void suite() {}
}
class E {
  void setup() {}
  void suite() {}
}
";
    assert_eq!(lines("junit-spelling", text), [3]);
    assert_eq!(lines("junit-static-suite", text), [8]);
}
