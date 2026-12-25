//! Behaviour of the rules about what becomes of assigned values that mirror
//! PMD's, where it depends on an option or differs from PMD's on purpose.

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
fn unused_variables_and_prefix_increments_are_reported_on_request() {
    let text = "\
class C {
  void m(int a) {
    int b = 1;
    int c = 1;
    f(++c);
    int unused = 1;
  }
}
";
    let rule = "unused-assignment";
    assert_eq!(lines(rule, text), []);
    let on = RawValue::Bool(true);
    assert_eq!(
        lines_with(rule, &[("report-unused-variables", on.clone())], text),
        [2, 3]
    );
    assert_eq!(
        lines_with(rule, &[("check-unused-prefix-increment", on)], text),
        [5]
    );
}

#[test]
fn what_a_finally_leads_to_depends_on_how_it_was_reached() {
    let text = "\
class C {
  int thrown() {
    int a = 0;
    try {
      a = f();
    } finally {
      g();
    }
    return a;
  }

  int caught() {
    int a = 0;
    try {
      a = f();
    } catch (E e) {
      g();
    } finally {
      g();
    }
    return a;
  }

  int left() {
    int a = 0;
    while (true) {
      try {
        if (f()) break;
        a = 1;
      } finally {
        g();
      }
      a = 2;
    }
    return a;
  }

  int read() {
    int a = 0;
    try {
      a = f();
    } finally {
      g(a);
    }
    return a;
  }
}
";
    assert_eq!(lines("unused-assignment", text), [3, 29]);
}

#[test]
fn a_method_that_ends_leaves_the_values_of_fields_to_others() {
    // PMD reports most of these.
    let text = "\
class C extends B {
  int f;
  volatile int v;

  void returned() {
    f = 1;
    if (a()) return;
    f = 2;
  }

  void called() {
    f = 1;
    a();
    f = 2;
  }

  void thrown() {
    f = 1;
    if (o.a()) throw new E();
    f = 2;
  }

  void watched() {
    v = 1;
    o.a();
    v = 2;
  }

  void lost() {
    f = 1;
    o.a();
    f = 2;
  }
}
";
    assert_eq!(lines("unused-assignment", text), [30]);
}

#[test]
fn conditions_may_be_left_early() {
    let text = "\
class C {
  int m(Object o) {
    int a = 0;
    if (f() && (a = 1) > 0) return a;
    return a;
  }

  int guarded(Object o) {
    int a = 0;
    return switch (o) {
      case String s when (a = 1) > 0 -> a;
      default -> a;
    };
  }

  int asserted() {
    int a = 0;
    assert (a = 1) > 0;
    return a;
  }

  int always() {
    int a = 0;
    if ((a = f()) > 0) return a;
    return a;
  }
}
";
    assert_eq!(lines("unused-assignment", text), [23]);
}

#[test]
fn only_some_annotations_excuse_a_field() {
    let text = "\
import lombok.Data;
import lombok.Setter;
import picocli.CommandLine;
class C {
  @Deprecated private int a = 1;
  @Setter private int b = 1;
  @CommandLine.Option(names = \"c\") private int c = 1;
  @Other private int d = 1;
}
@Data class D {
  private int a = 1;
}
";
    assert_eq!(lines("immutable-field", text), [5, 8]);

    let text = "\
import lombok.Data;
class C {
  @Deprecated private int a;
  @a.b.Bound private int b;
  void m() { a = 1; b = 1; f(a, b); }
}
@Data class D {
  private int a;
  void m() { a = 1; f(a); }
}
";
    let rule = "singular-field";
    assert_eq!(lines(rule, text), [4]);
    let ignored = RawValue::List(vec!["a.b.Bound".to_string()]);
    assert_eq!(
        lines_with(rule, &[("ignored-annotations", ignored)], text),
        [3]
    );
}

#[test]
fn a_field_that_could_not_be_final_is_not_reported() {
    let text = "\
enum E {
  ONE;
  static {
    ONE.next = null;
  }
  private Object next = null;
}
class C {
  private int left;
  private int qualified;
  private int counted;
  private int asserted;
  private int through = 1;
  private int child = 1;
  private int fine;

  C(boolean b) {
    fine = 1;
    C.this.qualified = 1;
    counted += 1;
    assert (asserted = 1) > 0;
    if (b) return;
    left = 1;
  }

  static void m(Sub s) {
    get().through = 2;
    s.child = 2;
  }

  static class Sub extends C {}
}
";
    assert_eq!(lines("immutable-field", text), [15]);
}

#[test]
fn many_nested_blocks_are_no_trouble() {
    let mut text = String::from("class C {\n  void m() {\n    int x = 0;\n");
    for _ in 0..60 {
        text.push_str("try { x = f(); } finally { ");
    }
    text.push_str(&"}".repeat(60));
    text.push_str("\n    f(x);\n  }\n}\n");
    assert_eq!(lines("unused-assignment", &text).first(), Some(&3));
}
