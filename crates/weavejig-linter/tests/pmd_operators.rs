//! Behaviour of the rules about operators, conditions and assignments that
//! mirror PMD's, where it depends on an option or is easy to get wrong.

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
fn literals_in_if_conditions() {
    let rule = "avoid-literals-in-if-condition";
    let text = "\
class C {
  void m(int i, String s, boolean[] flags) {
    if (i == 10) {}
    if (i == 0) {}
    if (i == -1) {}
    if (i == -2) {}
    if (\"a\".equals(s)) {}
    if (s.equals(\"b\")) {}
    if (i == 5 && s == null) {}
    if (i > 1 + 1) {}
    if (flags[3]) {}
    while (i == 7) {}
  }
}
";
    // Only the operands of the condition itself count, and a negated
    // number is not one of them.
    assert_eq!(lines(rule, text), [3, 7, 11]);
    // Every literal of the condition counts; `-2` is then a number.
    let deep = [("ignore-expressions", RawValue::Bool(false))];
    assert_eq!(lines_with(rule, &deep, text), [3, 6, 7, 8, 9, 10, 10, 11]);
    // Numbers are ignored as they are written.
    let ignored = [
        ("ignore-expressions", RawValue::Bool(false)),
        ("ignore-magic-numbers", list(&["10", "-2", "1"])),
    ];
    assert_eq!(lines_with(rule, &ignored, text), [4, 5, 7, 8, 9, 11]);
}

#[test]
fn only_the_first_assignment_to_a_parameter() {
    let text = "\
class C {
  C(int a) {
    a++;
  }
  void m(int a, int[] b, String c) {
    b[0] = 1;
    a = 1;
    a = 2;
    Runnable r = () -> {
      int d = 0;
      d = 1;
    };
    java.util.function.IntUnaryOperator f = v -> v = 1;
  }
}
";
    assert_eq!(lines("avoid-reassigning-parameters", text), [3, 7]);
}

#[test]
fn null_given_as_a_first_value_is_not_an_assignment_of_null() {
    let text = "\
class C {
  Object field;
  final Object constant;
  C(boolean b, Object p) {
    constant = null;
    field = null;
    Object first;
    first = null;
    Object either;
    if (b) {
      either = p;
    } else {
      either = null;
    }
    Object later = p;
    later = b ? p : null;
    Object tried;
    try {
      tried = p;
    } catch (RuntimeException e) {
      tried = null;
    }
  }
}
";
    assert_eq!(lines("null-assignment", text), [6, 16, 21]);
}

#[test]
fn confusing_ternary_options() {
    let rule = "confusing-ternary";
    let text = "\
class C {
  int m(int x, int y, Object o, boolean b) {
    if (x != y) {
      f();
    } else if (!b) {
      g();
    } else {
      h();
    }
    if (o != null) {
      f();
    } else {
      g();
    }
    if (o == null) {
      f();
    } else {
      g();
    }
    if (x != y && !b) {
      f();
    } else {
      g();
    }
    if (x != y || b) {
      f();
    } else {
      g();
    }
    if (!b) {
      f();
    }
    return !b ? x : y;
  }
}
";
    assert_eq!(lines(rule, text), [3, 5, 20, 33]);
    let no_chains = [("ignore-else-if", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &no_chains, text), [20, 33]);
    let then = [("null-check-branch", RawValue::Str("then".to_string()))];
    assert_eq!(lines_with(rule, &then, text), [3, 5, 10, 20, 33]);
    let otherwise = [("null-check-branch", RawValue::Str("Else".to_string()))];
    assert_eq!(lines_with(rule, &otherwise, text), [3, 5, 15, 20, 33]);
}

#[test]
fn loop_variable_options() {
    let rule = "avoid-reassigning-loop-variables";
    let text = "\
class C {
  void m(java.util.List<String> list, boolean b) {
    for (String s : list) {
      s = s.trim();
      f(s);
      s = s.strip();
    }
    for (int i = 0; i < 10; i++) {
      if (b) {
        i++;
      }
      i += 2;
      i = 5;
      if (b) {
        i = 6;
      }
    }
    for (int j = 10; --j > 0; ) {
      f(j);
    }
    int k;
    for (k = 0; k < 10; k++) {
      k++;
    }
  }
}
";
    assert_eq!(lines(rule, text), [4, 6, 10, 12, 13, 15, 18]);
    let first_only = [("foreach-reassign", RawValue::Str("firstOnly".to_string()))];
    assert_eq!(lines_with(rule, &first_only, text), [6, 10, 12, 13, 15, 18]);
    let allow = [
        ("foreach-reassign", RawValue::Str("allow".to_string())),
        ("for-reassign", RawValue::Str("allow".to_string())),
    ];
    assert!(lines_with(rule, &allow, text).is_empty());
    // A step under a condition is allowed, one that always runs is not;
    // with a plain assignment it is the other way round, as in PMD.
    let skip = [("for-reassign", RawValue::Str("skip".to_string()))];
    assert_eq!(lines_with(rule, &skip, text), [4, 6, 12, 15]);
}

#[test]
fn unnecessary_return_is_the_last_thing_that_runs() {
    let text = "\
class C {
  void a(int i) {
    if (i > 2) {
      return;
    }
    f();
  }
  void b(int i) {
    switch (i) {
      case 1:
        return;
      default:
        return;
    }
  }
  void c(int i) {
    for (;;) {
      return;
    }
  }
  void d(int i) {
    try {
      f();
      return;
    } finally {
      g();
    }
  }
  int e() {
    return 1;
  }
  Runnable r = () -> {
    return;
  };
}
";
    assert_eq!(lines("unnecessary-return", text), [13, 24, 33]);
}

#[test]
fn a_returned_variable_may_still_be_null() {
    let rule = "return-empty-collection-rather-than-null";
    let text = "\
import java.util.List;
class C {
  List<String> a(boolean b) {
    List<String> result = null;
    if (b) {
      result = make();
    }
    return result;
  }
  List<String> b(boolean b) {
    List<String> result = null;
    if (b) {
      result = make();
    } else {
      result = make();
    }
    return result;
  }
  int[] c(boolean b) {
    return b ? null : new int[0];
  }
  Object d() {
    return null;
  }
  List<String> e() {
    java.util.function.Supplier<Object> s = () -> {
      return null;
    };
    return make();
  }
  Other f() {
    return null;
  }
}
";
    assert_eq!(lines(rule, text), [8, 20]);
}

#[test]
fn null_checks_in_the_wrong_place() {
    let text = "\
class C {
  void m(String s, Object o) {
    if (s != null || s.isEmpty()) {}
    if (s == null && s.isEmpty()) {}
    if (s == null || s.isEmpty()) {}
    if (s != null && s.isEmpty()) {}
    if (s.isEmpty() && s != null) {}
    if (s.isEmpty() || s == null) {}
    if (f(s) && s != null) {}
    if (o != null && o instanceof String) {}
    if (o == null || !(o instanceof String)) {}
    if (o != null && s instanceof Object) {}
  }
}
";
    assert_eq!(lines("broken-null-check", text), [3, 4]);
    assert_eq!(lines("misplaced-null-check", text), [7, 8]);
    assert_eq!(lines("simplify-conditional", text), [10, 11]);
}

#[test]
fn assignments_to_self() {
    let text = "\
class C {
  int x;
  C(int x, C other) {
    x = x;
    this.x = x;
    this.x = this.x;
    other.x = other.x;
    this.x = other.x;
  }
  void m() {
    this.x = x;
    x += x;
  }
}
";
    assert_eq!(lines("idempotent-operations", text), [4, 6, 7, 11]);
}
