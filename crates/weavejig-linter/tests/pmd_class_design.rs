//! The PMD rules about how classes are put together, how they are named,
//! and `clone` and `finalize`: their options, and the cases where PMD's
//! line is not where one would guess.

use weavejig_linter::{RawValue, RuleSet, lint};
use weavejig_syntax::LineIndex;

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

#[test]
fn name_lengths() {
    let text = "\
class Abc {
  int ab;
  int abcdefghijklmnopqr;
  void ab() {}
  void m() {
    for (int i = 0; i < 3; i++) {}
    int xy = 1;
  }
}
";
    assert_eq!(lines("short-class-name", text), [1]);
    assert_eq!(
        lines_with("short-class-name", &[("minimum", RawValue::Int(3))], text),
        Vec::<u32>::new()
    );
    // A `for` loop's counter may be short.
    assert_eq!(lines("short-variable", text), [2, 7]);
    assert_eq!(
        lines_with("short-variable", &[("minimum", RawValue::Int(2))], text),
        Vec::<u32>::new()
    );
    assert_eq!(lines("long-variable", text), [3]);
    // Longer than `minimum`, which is 17 characters.
    assert_eq!(
        lines_with("long-variable", &[("minimum", RawValue::Int(18))], text),
        Vec::<u32>::new()
    );
    assert_eq!(lines("short-method-name", text), [4, 5]);
    assert_eq!(
        lines_with("short-method-name", &[("minimum", RawValue::Int(2))], text),
        [5]
    );
}

#[test]
fn linguistic_naming() {
    let text = "\
import java.util.function.Predicate;
class C {
  int isCount;
  Predicate<String> isEmpty;
  C setName(String n) { return this; }
  int setSize(int s) { return s; }
  int isReady() { return 0; }
  void isDone() {}
  void getValue() {}
  void toText() {}
}
";
    let rule = "linguistic-naming";
    // A setter may return its own class, to be chained; a question that
    // returns nothing is not taken for a question; a predicate answers one.
    assert_eq!(lines(rule, text), [3, 6, 7, 9, 10]);
    let no = RawValue::Bool(false);
    assert_eq!(
        lines_with(rule, &[("check-setters", no.clone())], text),
        [3, 7, 9, 10]
    );
    assert_eq!(
        lines_with(rule, &[("check-fields", no.clone())], text),
        [6, 7, 9, 10]
    );
    assert_eq!(
        lines_with(rule, &[("check-getters", no)], text),
        [3, 6, 7, 10]
    );
}

#[test]
fn compact_record_constructors_are_not_unnecessary() {
    let text = "\
class C {
  C() {}
  record P(int x) {
    P {}
  }
}
";
    assert_eq!(lines("unnecessary-constructor", text), [2]);
}

#[test]
fn constants_in_interface() {
    let text = "\
interface Only {
  int A = 1;
}
interface WithMethod {
  int B = 2;
  void m();
}
";
    let rule = "constants-in-interface";
    assert_eq!(lines(rule, text), [2]);
    assert_eq!(
        lines_with(
            rule,
            &[("ignore-if-has-methods", RawValue::Bool(false))],
            text
        ),
        [2, 5]
    );
}
