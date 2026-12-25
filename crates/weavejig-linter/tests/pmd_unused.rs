//! Behaviour of the rules about unused declarations and variables that
//! could be `final` that mirror PMD's, where it depends on an option or
//! is easy to get wrong.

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
fn unused_private_fields() {
    let rule = "unused-private-field";
    let text = "\
class C {
  private int unused;
  private int read;
  private static final long serialVersionUID = 1L;
  @Deprecated private int annotated;
  int visible;
  int get() { return read; }
}
";
    // A serialization field is used without being read, and an annotated
    // field may be read by whatever reads the annotation.
    assert_eq!(lines(rule, text), [2]);
    let named = [("ignored-field-names", RawValue::List(vec![]))];
    assert_eq!(lines_with(rule, &named, text), [2, 4]);
    let annotations = [(
        "report-for-annotations",
        RawValue::List(vec!["java.lang.Deprecated".to_string()]),
    )];
    assert_eq!(lines_with(rule, &annotations, text), [2, 5]);
}

#[test]
fn members_used_through_enum_constants() {
    let text = "\
enum Mode {
  LOCAL(1), REMOTE(2);
  static { LOCAL.set(3); }
  private final int code;
  private final int spare;
  Mode(int code) { this.code = code; this.spare = code; }
  private void set(int x) {}
  private void reset() {}
  static boolean isLocal(int code) { return LOCAL.code == code; }
}
";
    assert_eq!(lines("unused-private-field", text), [5]);
    assert_eq!(lines("unused-private-method", text), [8]);
}

#[test]
fn members_named_by_annotations() {
    let text = "\
class Tests {
  private static final int[] SIZES = {1};
  private static final int[] ALSO = {1};
  private static int[] bySize = {1};
  private static int[] other = {1};
  @FieldSource(\"SIZES\") void a(int size) {}
  @FieldSource({\"x\", \"Tests#ALSO\"}) void b(int size) {}
  @FieldSource void bySize(int size) {}
  @ClusterTemplate(\"config\") void c() { log(\"other\"); log(\"spare\"); }
  private static int config() { return 1; }
  private static int spare() { return 1; }
}
";
    assert_eq!(lines("unused-private-field", text), [5]);
    assert_eq!(lines("unused-private-method", text), [11]);
}

#[test]
fn unused_formal_parameters() {
    let rule = "unused-formal-parameter";
    let text = "\
class C {
  private void a(int used, int spare) { System.out.println(used); }
  void b(int spare) {}
  private void c(int spare);
}
";
    // Only private methods, by default, and only those with a body.
    assert_eq!(lines(rule, text), [2]);
    let all = [("check-all", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &all, text), [2, 3]);
}

#[test]
fn unused_local_variables_and_private_methods() {
    let text = "\
class C {
  void m() {
    int spare = 1;
    int used = 2;
    System.out.println(used);
    Runnable r = this::helper;
    r.run();
  }
  private void helper() {}
  private void never() {}
  private void overloaded(int i) {}
  void callsOne() { overloaded(1); }
}
";
    assert_eq!(lines("unused-local-variable", text), [3]);
    // A method reference uses a method as a call does.
    assert_eq!(lines("unused-private-method", text), [10]);
}

#[test]
fn locals_that_could_be_final() {
    let rule = "local-variable-could-be-final";
    let text = "\
class C {
  void m(java.util.List<String> names) {
    int once = 1;
    int twice = 1;
    twice = 2;
    final int done = 3;
    for (String name : names) {
      System.out.println(name + once + twice + done);
    }
  }
}
";
    assert_eq!(lines(rule, text), [3, 7]);
    let loops = [("ignore-for-each-decl", RawValue::Bool(true))];
    assert_eq!(lines_with(rule, &loops, text), [3]);
}

#[test]
fn arguments_that_could_be_final() {
    let rule = "method-argument-could-be-final";
    let text = "\
abstract class C {
  void m(int read, final int done, int written) {
    written = read + done;
  }
  abstract void n(int none);
}
";
    // A parameter that is assigned cannot be final; one without a body to
    // be read in is not reported.
    assert_eq!(lines(rule, text), [2]);
}
