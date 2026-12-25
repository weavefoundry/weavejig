//! Behaviour of the rules about constructors that mirror PMD's, where it
//! differs from PMD's on purpose or is easy to break.

use weavejig_linter::{RuleSet, lint};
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

#[test]
fn compact_constructors_assign_static_fields_too() {
    let text = "\
record R(int a) {
  static int count;

  R {
    count++;
  }

  static void m() {
    count++;
  }
}
";
    assert_eq!(lines("assignment-to-non-final-static", text), [5]);
}

#[test]
fn a_call_without_a_receiver_may_be_of_a_class_around() {
    let text = "\
import java.util.ArrayList;
class Outer {
  class One extends ArrayList<String> {
    One() {
      add(\"a\");
      help();
    }
  }

  void help() {}
}
class Other extends Unknown {
  class Two extends ArrayList<String> {
    Two() {
      add(\"a\");
      this.add(\"a\");
    }
  }
}
class Three extends Thread {
  Three() {
    setDaemon(true);
    start();
  }
}
";
    assert_eq!(
        lines("constructor-calls-overridable-method", text),
        [5, 16, 23]
    );
}

#[test]
fn overloads_are_told_apart_where_the_file_shows_the_types() {
    let text = "\
class C {
  C(String s, Unknown u) {
    m(1);
    m(s);
    m(u);
    n(u.v());
  }

  private void m(int a) {}

  void m(String a) {}

  private void m(Unknown a) {}

  private void n(Unknown a) {}

  void n(Object a) {}
}
";
    assert_eq!(lines("constructor-calls-overridable-method", text), [4]);
}
