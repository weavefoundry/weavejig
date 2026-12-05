//! The options of the PMD rules about literals and string building.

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

#[test]
fn use_underscores_in_numeric_literals() {
    let rule = "use-underscores-in-numeric-literals";
    let text = "\
class C {
  int a = 1234;
  int b = 12345;
  int c = 12_345;
  int d = 1_23_45;
  long e = 0xFFFFFFFFL;
  double f = 1.2345;
  double g = 1.234_5;
}
";
    assert_eq!(lines(rule, text), [3, 5]);
    let wider = [("acceptable-decimal-length", RawValue::Int(5))];
    assert_eq!(lines_with(rule, &wider, text), [5]);
}

#[test]
fn avoid_duplicate_literals() {
    let rule = "avoid-duplicate-literals";
    let text = "\
class C {
  @Named(\"name\") void a() {}
  @Named(\"name\") void b() {}
  @Named(\"name\") void c() {}
  void m() {
    String s = \"name\";
    String t = \"thrice\" + \"thrice\" + \"thrice\";
    String u = \"ab\" + \"ab\" + \"ab\" + \"ab\";
  }
}
";
    assert_eq!(lines(rule, text), [2]);
    let three = [("max-duplicate-literals", RawValue::Int(3))];
    assert_eq!(lines_with(rule, &three, text), [2, 7]);
    let short = [("minimum-length", RawValue::Int(2))];
    assert_eq!(lines_with(rule, &short, text), [2, 8]);
    let skip = [("skip-annotations", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &skip, text), Vec::<u32>::new());
    let except = [("exception-list", RawValue::List(vec!["name".to_string()]))];
    assert_eq!(lines_with(rule, &except, text), Vec::<u32>::new());
}

#[test]
fn consecutive_literal_appends() {
    let rule = "consecutive-literal-appends";
    let text = "\
class C {
  void two(StringBuilder sb) {
    sb.append(\"a\").append(\"b\");
  }
  void three(StringBuilder sb) {
    sb.append(\"a\").append(\"b\").append(\"c\");
  }
}
";
    assert_eq!(lines(rule, text), [3, 6]);
    let two = [("threshold", RawValue::Int(2))];
    assert_eq!(lines_with(rule, &two, text), [6]);
    let three = [("threshold", RawValue::Int(3))];
    assert_eq!(lines_with(rule, &three, text), Vec::<u32>::new());
}
