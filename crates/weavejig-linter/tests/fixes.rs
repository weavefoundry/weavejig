//! How fixes are applied, whatever the rules.

use weavejig_linter::{RuleSet, apply_fixes, fix_all, lint};

fn rules(ids: &[&str]) -> RuleSet {
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    RuleSet::from_selection(Some(&ids), &[]).unwrap()
}

#[test]
fn rules_that_undo_each_other_come_to_an_end() {
    // One wants `{}` and the other `{ }`.
    let rules = rules(&["google-right-curly", "whitespace-around"]);
    let outcome = fix_all("class A {\n  void f() { }\n}\n", &rules);
    assert_eq!(outcome.text, "class A {\n  void f() {}\n}\n");
    assert!(outcome.remaining.iter().all(|left| left.fix.is_none()));
    assert!(
        outcome
            .remaining
            .iter()
            .all(|left| left.rule == "whitespace-around")
    );
    // And the result does not depend on where it started.
    assert_eq!(fix_all(&outcome.text, &rules).text, outcome.text);
}

#[test]
fn edits_of_one_fix_may_touch() {
    let text = "/**\n * <p></p>\n */\nclass A {}\n";
    let rules = rules(&["javadoc-paragraph"]);
    let (fixed, applied) = apply_fixes(text, &lint(text, &rules));
    assert!(applied > 0);
    assert!(!fixed.contains("</p>"), "{fixed}");
}

#[test]
fn brackets_with_annotations_are_left_where_they_are() {
    let text = "class A {\n  int a @B [];\n  int b[];\n}\n";
    let outcome = fix_all(text, &rules(&["array-type-style"]));
    assert_eq!(outcome.text, "class A {\n  int a @B [];\n  int[] b;\n}\n");
}

#[test]
fn non_sealed_is_one_word() {
    let text = "sealed class A permits B { }\n\nnon-sealed class B extends A { }\n";
    assert!(lint(text, &rules(&["whitespace-around", "operator-wrap"])).is_empty());
}

#[test]
fn fixing_again_changes_nothing_where_fixes_go_in_circles() {
    // The comment goes by the line after it, and that by the comment.
    let text = "class A {\n  int[] a = {6, 30, 54\n// c\n, 78,\n      1,\n   2};\n}\n";
    let rules = rules(&["comments-indentation", "indentation"]);
    let once = fix_all(text, &rules);
    assert_eq!(fix_all(&once.text, &rules).text, once.text);
}

#[test]
fn override_is_added_where_every_version_of_java_allows_it() {
    let text = "\
import java.util.*;
abstract class A<E> implements List<E> {
  public boolean addFirst(E e) { return true; }
  public E getFirst() { return null; }
  public int size() { return 1; }
}
abstract class B<E> implements SequencedCollection<E> {
  public E getFirst() { return null; }
}
";
    let rules = rules(&["missing-override-pmd"]);
    // A `List` has `getFirst` since Java 21 only, but a class that names
    // `SequencedCollection` is for that anyway. `addFirst` of a `List`
    // returns nothing.
    assert_eq!(lint(text, &rules).len(), 3);
    let fixed = fix_all(text, &rules).text;
    let expected = text.replace("  public int size", "  @Override\n  public int size");
    let (before, after) = expected.split_at(expected.find("abstract class B").unwrap());
    let after = after.replace("  public E", "  @Override\n  public E");
    assert_eq!(fixed, format!("{before}{after}"));
}
