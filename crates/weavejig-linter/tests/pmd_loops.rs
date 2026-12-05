//! Behaviour of the rules about loops, switches and the shape of statements
//! that mirror PMD's, where it depends on an option or is easy to get
//! wrong.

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

fn list(items: &[&str]) -> RawValue {
    RawValue::List(items.iter().map(|item| item.to_string()).collect())
}

#[test]
fn for_loop_variable_count() {
    let rule = "for-loop-variable-count";
    let text = "\
class C {
  void m() {
    for (int i = 0, j = 0; i < 3; i++) {}
    for (int i = 0, j = 0, k = 0; i < 3; i++) {}
    for (int i = 0; i < 3; i++) {}
  }
}
";
    assert_eq!(lines(rule, text), [3, 4]);
    assert_eq!(
        lines_with(rule, &[("maximum-variables", RawValue::Int(2))], text),
        [4]
    );
}

#[test]
fn branching_statement_as_last_in_loop() {
    let rule = "avoid-branching-statement-as-last-in-loop";
    let text = "\
class C {
  int m(int[] a) {
    for (int i : a) {
      if (i > 0) {}
      break;
    }
    while (true) {
      continue;
    }
    do {
      return 1;
    } while (true);
  }
}
";
    assert_eq!(lines(rule, text), [5, 8, 11]);
    let only_return = [
        ("check-break-loop-types", list(&[])),
        ("check-continue-loop-types", list(&[])),
    ];
    assert_eq!(lines_with(rule, &only_return, text), [11]);
}

#[test]
fn too_few_branches_for_switch() {
    let rule = "too-few-branches-for-switch";
    let text = "\
class C {
  void m(int i) {
    switch (i) {
      case 1: break;
      default: break;
    }
    switch (i) {
      case 1: break;
      case 2: break;
      default: break;
    }
  }
}
";
    assert_eq!(lines(rule, text), [3]);
    let four = [("minimum-number-case-for-a-switch", RawValue::Int(4))];
    assert_eq!(lines_with(rule, &four, text), [3, 7]);
}

#[test]
fn labeled_statements() {
    let rule = "labeled-statement";
    let text = "\
class C {
  void m() {
    outer:
    for (int i = 0; i < 3; i++) {
      continue outer;
    }
    unused:
    for (int i = 0; i < 3; i++) {}
    block:
    {
      break block;
    }
  }
}
";
    // A label nothing jumps to is not reported, even on a loop.
    assert_eq!(lines(rule, text), [9]);
    assert_eq!(
        lines_with(rule, &[("allow-loops", RawValue::Bool(false))], text),
        [3, 9]
    );
}

#[test]
fn only_one_return() {
    let rule = "only-one-return";
    let text = "\
class C {
  int m(int i) {
    if (i > 0) {
      return 1;
    }
    return 0;
  }

  public boolean equals(Object o) {
    if (o == null) return false;
    return true;
  }
}
";
    assert_eq!(lines(rule, text), [4]);
    assert_eq!(
        lines_with(rule, &[("ignored-method-names", list(&[]))], text),
        [4, 10]
    );
}

#[test]
fn objects_made_in_loops() {
    let rule = "avoid-instantiating-objects-in-loops";
    let text = "\
import java.util.List;

class C {
  void m(List<StringBuilder> out) {
    for (int i = 0; i < 3; i++) {
      StringBuilder b = new StringBuilder();
      out.add(new StringBuilder());
      throw new IllegalStateException();
    }
    StringBuilder outside = new StringBuilder();
  }
}
";
    // Added to a collection, each object is kept, so it has to be new.
    assert_eq!(lines(rule, text), [6]);
}

#[test]
fn arrays_copied_into_lists() {
    let rule = "use-arrays-as-list";
    let text = "\
import java.util.ArrayList;
import java.util.List;

class C {
  List<String> m(String[] array, List<String> list) {
    for (String s : array) {
      list.add(s);
    }
    for (int i = 0; i < array.length; i++) {
      list.add(array[i]);
    }
    for (String s : array) {
      if (s.isEmpty()) continue;
      list.add(s);
    }
    for (String s : array) {
      list.add(s.trim());
    }
    return list;
  }
}
";
    assert_eq!(lines(rule, text), [7, 10]);
}
