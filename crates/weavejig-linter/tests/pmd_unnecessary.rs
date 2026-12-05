//! Behaviour of the rules about code that says nothing that mirror PMD's,
//! where it depends on an option or is easy to get wrong.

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
fn annotation_value_elements() {
    let rule = "unnecessary-annotation-value-element";
    let text = "\
class C {
  @SuppressWarnings(value = \"unchecked\") void a() {}
  @SuppressWarnings(\"unchecked\") void b() {}
  @Retention(value = RUNTIME, other = 1) void c() {}
}
";
    // Only an annotation's only element, and only when it is `value`.
    assert_eq!(lines(rule, text), [2]);
}

#[test]
fn qualified_this() {
    let rule = "useless-qualified-this";
    let text = "\
class Outer {
  int x;
  int a() { return Outer.this.x; }
  class Inner {
    int b() { return Outer.this.x; }
    int c() { return Inner.this.hashCode(); }
  }
}
";
    // Only where the class named is the one the code is in.
    assert_eq!(lines(rule, text), [3, 6]);
}

#[test]
fn comment_size() {
    let rule = "comment-size";
    let text = "\
class C {
  /**
   * one
   * two
   * three
   */
  void m() {}
  // a short comment
  void n() {}
}
";
    assert_eq!(lines(rule, text), Vec::<u32>::new());
    let short = [("max-lines", RawValue::Int(2))];
    assert_eq!(lines_with(rule, &short, text), [2]);
    let narrow = [("max-line-length", RawValue::Int(10))];
    assert_eq!(lines_with(rule, &narrow, text), [8]);
    // A long line may start with a character of several bytes: the range
    // reported must not end inside it.
    let wide = "class C {\n  /*\n  \u{65e5}\u{672c}\u{8a9e} is not one byte a character\n  */\n  void m() {}\n}\n";
    let diagnostics = lint(
        wide,
        &RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap(),
    );
    assert!(diagnostics.is_empty());
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    rules
        .set_option(rule, "max-line-length", RawValue::Int(10))
        .unwrap();
    let diagnostics = lint(wide, &rules);
    assert_eq!(diagnostics.len(), 1);
    let range = diagnostics[0].range;
    assert!(wide.is_char_boundary(usize::from(range.start())));
    assert!(wide.is_char_boundary(usize::from(range.end())));
    assert_eq!(
        &wide[usize::from(range.start())..usize::from(range.end())],
        "\u{65e5}"
    );
}

#[test]
fn dangling_javadoc() {
    let rule = "dangling-javadoc";
    let text = "\
/** The package. */
package p;

/** Before an import. */
import java.util.List;

/** First. */
/** The class. */
class C {
  /** Before the annotations, which is where it belongs. */
  @Deprecated
  /** Between the annotations and the method. */
  void m() {
    /** In a body. */
    int x = 1;
  }

  /** Before a comment and a field. */
  // a comment
  int f;

  /** Before an initializer. */
  static {}

  /** At the end. */
}
";
    // Only the last Javadoc comment before a declaration documents it.
    assert_eq!(lines(rule, text), [4, 7, 12, 14, 22, 25]);
}
