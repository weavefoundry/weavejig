//! Behaviour of the rules that mirror PMD's and go by the types of
//! expressions, where it depends on an option or is easy to get wrong.

use weavejig_linter::{RawValue, RuleSet, apply_fixes, lint};
use weavejig_syntax::LineIndex;

fn rules(rule: &str, options: &[(&str, RawValue)]) -> RuleSet {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    rules
}

/// Lints `text` with one rule and returns the 1-based lines it reports.
fn lines(rule: &str, text: &str) -> Vec<u32> {
    let index = LineIndex::new(text);
    lint(text, &rules(rule, &[]))
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

/// What `text` is once all that one rule reports is fixed.
fn fixed(rule: &str, text: &str) -> String {
    apply_fixes(text, &lint(text, &rules(rule, &[]))).0
}

#[test]
fn sizes_of_collections() {
    let text = "\
import java.util.*;
class C {
  boolean a(List<String> l) { return l.size() == 0; }
  boolean b(Map<String, String> m) { return 0 < m.size(); }
  boolean c(Set<String> s) { return s.size() > 1; }
  boolean d(BitSet s) { return s.size() == 0; }
  boolean isEmpty(List<String> l) { return l.size() < 1; }
}
";
    let rule = "use-collection-is-empty";
    assert_eq!(lines(rule, text), [3, 4, 7]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("return l.isEmpty(); }"), "{fixed}");
    assert!(fixed.contains("return !m.isEmpty(); }"), "{fixed}");
    // It may be what `isEmpty()` calls.
    assert!(fixed.contains("return l.size() < 1; }"), "{fixed}");
}

#[test]
fn diamonds() {
    let text = "\
import java.util.*;
class C<T> {
  List<String> a = new ArrayList<String>();
  List<T> b = new ArrayList();
  Object c = new ArrayList<String>();
  Iterable<? extends Number> d = new ArrayList<Integer>();
  int e = new ArrayList<String>().size();
  void f() { var f = new ArrayList<String>(); }
  Comparator<T> g = new Comparator<T>() {
    public int compare(T a, T b) { return 0; }
  };
  List<String> h() { return new LinkedList<String>(a); }
  List<Object> i = new ArrayList(a);
}
";
    let rule = "use-diamond-operator";
    assert_eq!(lines(rule, text), [3, 4, 5, 6, 9, 12, 13]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("a = new ArrayList<>();"), "{fixed}");
    assert!(fixed.contains("b = new ArrayList<>();"), "{fixed}");
    assert!(fixed.contains("return new LinkedList<>(a);"), "{fixed}");
    // Another type, or one that only newer versions of Java infer.
    assert!(fixed.contains("c = new ArrayList<String>();"), "{fixed}");
    assert!(fixed.contains("d = new ArrayList<Integer>();"), "{fixed}");
    assert!(fixed.contains("g = new Comparator<T>() {"), "{fixed}");
    assert!(fixed.contains("i = new ArrayList(a);"), "{fixed}");
}

#[test]
fn default_character_sets() {
    let text = "\
import java.io.*;
import java.nio.charset.StandardCharsets;
class C {
  byte[] a(String s) { return s.getBytes(); }
  byte[] b(String s) { return s.getBytes(StandardCharsets.UTF_8); }
  Reader c(InputStream in) { return new InputStreamReader(in); }
  Reader d(InputStream in) { return new InputStreamReader(in, \"UTF-8\"); }
  Writer e(Writer out) { return new PrintWriter(out); }
  Writer f(OutputStream out) { return new PrintWriter(out); }
  String g(byte[] bytes) { return new String(bytes); }
  String h(char[] chars) { return new String(chars); }
}
";
    assert_eq!(lines("reliance-on-default-charset", text), [4, 6, 9, 10]);
}

#[test]
fn enums_and_switches() {
    let text = "\
class C {
  enum E { A, B }
  sealed interface S permits X, Y {}
  record X() implements S {}
  record Y() implements S {}
  boolean a(E e) { return e.equals(E.A); }
  boolean b(String e) { return e.equals(\"A\"); }
  int c(E e) {
    return switch (e) { case A -> 1; case B -> 2; default -> 3; };
  }
  int d(E e) {
    return switch (e) { case A -> 1; default -> 3; };
  }
  int e(S s) {
    return switch (s) { case X x -> 1; case Y y -> 2; default -> 3; };
  }
  int f(S s) {
    return switch (s) { case X x when a(null) -> 1; case Y y -> 2; default -> 3; };
  }
}
";
    assert_eq!(lines("enum-comparison", text), [6]);
    // A guard may say no.
    assert_eq!(lines("exhaustive-switch-has-default", text), [9, 15]);
}

#[test]
fn interfaces_for_lambdas() {
    let text = "\
interface A { void a(); default void b() {} }
interface B { void a(); void b(); }
interface C extends B { default void a() {} }
interface D { boolean equals(Object other); int compare(int a, int b); }
@FunctionalInterface interface E { void a(); }
interface F { <T> void a(T t); }
interface G extends F { <U> void a(U u); }
";
    let rule = "implicit-functional-interface";
    assert_eq!(lines(rule, text), [1, 3, 4, 6, 7]);
}

#[test]
fn calendars_for_the_time() {
    let text = "\
import java.util.*;
class C {
  Date a() { return Calendar.getInstance().getTime(); }
  Date b() { Calendar c = Calendar.getInstance(); return c.getTime(); }
  Date c() { Calendar c = Calendar.getInstance(); c.add(1, 1); return c.getTime(); }
}
";
    assert_eq!(lines("avoid-calendar-date-creation", text), [3, 4]);
}

#[test]
fn branches_that_are_the_same() {
    let text = "\
class C {
  int a(boolean x) { if (x) { return 1; } else return 1; }
  int b(boolean x) { if (x) { return 1; } else { return 2; } }
  int c(boolean x) { return x ? 1 : 1; }
  int d(boolean x) { if (x) { return 1; } return 1; }
}
";
    assert_eq!(lines("identical-conditional-branches", text), [2, 4]);
}

#[test]
fn casts() {
    let text = "\
import java.util.*;
class C {
  int a(int i) { return (int) i; }
  double b(int i) { return (double) i / 2; }
  long c(int i) { long l = (long) i; return l; }
  int d(char c) { return -(int) c; }
  void e(Object o) {} void e(String s) {}
  void f(String s) { e((Object) s); }
  String g(List<String> l) { return (String) l.get(0); }
}
";
    let rule = "unnecessary-cast";
    assert_eq!(lines(rule, text), [3, 5, 6, 9]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("{ return i; }"), "{fixed}");
    assert!(fixed.contains("long l = i;"), "{fixed}");
    assert!(fixed.contains("{ return l.get(0); }"), "{fixed}");
}

#[test]
fn boxing() {
    let text = "\
import java.util.*;
class C {
  Integer a(int i) { return Integer.valueOf(i); }
  int b(Integer i) { return i.intValue(); }
  Object c(int i) { return Long.valueOf(i); }
  void d(List<Integer> l, int i) { l.remove(Integer.valueOf(i)); }
  boolean e(Integer i, Integer j) { return i.intValue() == j.intValue(); }
}
";
    let rule = "unnecessary-boxing";
    // One of the two in the comparison has to stay.
    assert_eq!(lines(rule, text), [3, 4, 7]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("Integer a(int i) { return i; }"), "{fixed}");
    assert!(fixed.contains("int b(Integer i) { return i; }"), "{fixed}");
}

#[test]
fn arrays_for_varargs() {
    let text = "\
import java.util.*;
class C {
  List<String> a() { return Arrays.asList(new String[] { \"a\", \"b\" }); }
  void b(Object... o) { b(new Object[] { null }); b(new Object[] { o, 1 }); }
  void c(String[] s) { c(new String[] { \"a\" }); }
}
";
    let rule = "unnecessary-varargs-array-creation";
    assert_eq!(lines(rule, text), [3, 4]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("Arrays.asList(\"a\", \"b\")"), "{fixed}");
}

#[test]
fn comments_on_overriding_methods_and_accessors() {
    let text = "\
/** A class. */
public class C implements Comparable<C> {
  /// The size.
  private int size;
  public int getSize() { return size; }
  public int compareTo(C other) { return 0; }
  public boolean equals(Object other) { return true; }
  public int compute() { return 1; }
  /* Not Javadoc. */
  protected void walk() {}
  void rest() {}
  private static final long serialVersionUID = 1L;
}
";
    let rule = "comment-required";
    assert_eq!(lines(rule, text), [8, 10]);
}

#[test]
fn types_that_should_be_written() {
    let text = "\
import java.util.*;
class C {
  void m(Map<String, List<Integer>> map) {
    var a = -1;
    var b = new C();
    var c = (String) null;
    for (var d : map.entrySet()) {}
    var e = map;
    java.util.function.Function<String, String> f = (var g) -> g;
  }
}
";
    let rule = "use-explicit-types";
    assert_eq!(lines(rule, text), [4, 5, 6, 7, 8]);
    let allowed = |option: &str, value: RawValue| {
        let index = LineIndex::new(text);
        lint(text, &rules(rule, &[(option, value)]))
            .iter()
            .map(|d| index.line_col(text, d.range.start()).line)
            .collect::<Vec<u32>>()
    };
    let yes = || RawValue::Bool(true);
    assert_eq!(allowed("allow-literals", yes()), [5, 6, 7, 8]);
    assert_eq!(allowed("allow-ctors", yes()), [4, 6, 7, 8]);
    assert_eq!(allowed("allow-casts", yes()), [4, 5, 7, 8]);
    assert_eq!(allowed("allow-loop-variable", yes()), [4, 5, 6, 8]);
    // `Map<String, List<Integer>>`, `Map.Entry<String, List<Integer>>`.
    let long = "allow-long-type-names";
    assert_eq!(allowed(long, RawValue::Int(26)), [4, 5, 6]);
    assert_eq!(allowed(long, RawValue::Int(27)), [4, 5, 6, 8]);
}

#[test]
fn declarations_at_the_start() {
    let text = "\
class C {
  C() {
    super();
    int b;
    int a;
  }
  void m() {
    int d;
    String c;
    foo();
    int e;
    var f = 1;
  }
  void n() {
    int g = 1;
  }
}
";
    let rule = "local-variable-declaration-should-be-at-start-of-block";
    assert_eq!(lines(rule, text), [4, 5, 11, 15]);
    let index = LineIndex::new(text);
    let options = [
        ("sort-by", RawValue::Str("name".into())),
        ("require-before-this-super", RawValue::Bool(false)),
    ];
    let found: Vec<u32> = lint(text, &rules(rule, &options))
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect();
    assert_eq!(found, [5, 9, 11, 15]);
}

#[test]
fn assertions_that_fit() {
    let text = "\
import static org.junit.jupiter.api.Assertions.*;
class C {
  void m(Object a, Object b, boolean c, int i, double d) {
    assertTrue(a.equals(b), \"message\");
    assertFalse(!c);
    assertEquals(null, a, () -> \"message\");
    assertEquals(true, c);
    assertEquals(1.0, 2.0, 0.1);
    assertEquals(1, 1L);
    assertTrue(i > 1);
    other.assertTrue(a == b);
    assertEquals(\"a\", \"b\");
  }
}
";
    let rule = "simplifiable-test-assertion";
    assert_eq!(lines(rule, text), [4, 5, 6, 7, 12]);
    // Those of some other framework are unknown.
    let other = text.replace("org.junit.jupiter.api.Assertions", "org.x.Checks");
    assert_eq!(lines(rule, &other), []);
}

#[test]
fn assert_in_tests() {
    let text = "\
import org.junit.*;
class C {
  @Test public void a() { assert true; }
  @Before public void b() { assert true; }
  void c() { assert true; }
  @Test public void d() { run(() -> { assert true; }); }
}
";
    assert_eq!(lines("assert-statement-in-test", text), [3, 4]);
}

#[test]
fn super_in_android_classes() {
    let text = "\
import android.app.Activity;
class C extends Activity {
  void onCreate(Bundle b) { foo(); super.onCreate(b); }
  void onStart() { super.onStart(); foo(); }
  void onStop() { super.onStop(); foo(); }
  void onPause() { foo(); super.onPause(); }
}
class D { void onCreate(Bundle b) { foo(); } }
";
    assert_eq!(lines("call-super-first", text), [3]);
    assert_eq!(lines("call-super-last", text), [5]);
}

#[test]
fn private_members_used_by_other_classes() {
    let text = "\
class C {
  private int used;
  private int own;
  private static final int CONSTANT = 1;
  private void call() { own = 1; }
  private C() {}
  private C(int i) { this(); }
  class Inner {
    int a() { call(); new C(1); return used + CONSTANT; }
  }
}
";
    assert_eq!(lines("accessor-method-generation", text), [2, 5]);
    assert_eq!(lines("accessor-class-generation", text), [7]);
}

#[test]
fn classes_that_do_too_much() {
    let branches = "if (a > 1 && a < 9) {} ".repeat(23);
    let text = format!(
        "\
class God {{
  int a, b;
  Other o;
  void m() {{ {branches} }}
  void n() {{ o.x = 1; o.x++; o.getX(); o.setX(o.x); }}
  int o() {{ return o.y; }}
  void p() {{}}
}}
class Other {{ int x; static int y; int getX() {{ return x; }} void setX(int x) {{}} }}
"
    );
    let rule = "god-class";
    // `y` is no part of an object.
    assert_eq!(lines(rule, &text), []);
    let foreign = text.replace("static int y", "int y");
    assert_eq!(lines(rule, &foreign), [1]);
    // Now a third of the pairs of methods share a field.
    let connected = foreign.replace("{ o.x = 1;", "{ a = 1; o.x = 1;");
    assert_eq!(lines(rule, &connected), []);
}

#[test]
fn classes_that_do_nothing() {
    let text = "\
class C {
  public int a, b;
  private int _c;
  int getC() { return _c; }
  void setC(int c) { _c = c; }
}
";
    let rule = "data-class";
    assert_eq!(lines(rule, text), [1]);
    let working = text.replace("  private int _c;", "  private int _c; void work() {}");
    assert_eq!(lines(rule, &working), []);
}

#[test]
fn classes_with_many_types() {
    let text = "\
class C {
  A a; B[] b; java.util.List<A> c; String d; int e; C f;
  A m(A a) { B b; try { } catch (E e) { } }
  class D { X x; Y y; Z z; V v; }
}
";
    let rule = "coupling-between-objects";
    let with_threshold = |threshold| {
        let rules = rules(rule, &[("threshold", RawValue::Int(threshold))]);
        lint(text, &rules).len()
    };
    assert_eq!(with_threshold(3), 2);
    assert_eq!(with_threshold(4), 0);
}

/// Like [`lines`], with options.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let index = LineIndex::new(text);
    lint(text, &rules(rule, options))
        .iter()
        .map(|d| index.line_col(text, d.range.start()).line)
        .collect()
}

fn list(items: &[&str]) -> RawValue {
    RawValue::List(items.iter().map(ToString::to_string).collect())
}

#[test]
fn threads_in_applications() {
    let text = "\
import java.util.concurrent.*;
class C {
  Runnable a() { return () -> { }; }
  void b() { new Thread(a()).start(); }
  ExecutorService c = Executors.newCachedThreadPool();
  ClassLoader d() { return Thread.currentThread().getContextClassLoader(); }
  String e() { return Thread.currentThread().getName(); }
  void f(Unknown thread) { thread.start(); }
}
";
    assert_eq!(lines("do-not-use-threads", text), [4, 5, 7]);
}

#[test]
fn names_of_enterprise_beans() {
    let text = "\
import jakarta.ejb.*;
interface Cart extends EJBObject { }
interface CartRemote extends EJBLocalHome { }
class Shop implements SessionBean { static int count; static final int MAX = 1; }
class ShopBean implements SessionBean { }
";
    let rules = [
        ("remote-interface-naming-convention", vec![]),
        ("local-home-naming-convention", vec![3]),
        ("mdb-and-session-bean-naming-convention", vec![4]),
        ("static-ejb-field-should-be-final", vec![4]),
    ];
    for (rule, expected) in rules {
        assert_eq!(lines(rule, text), expected, "{rule}");
    }
}

#[test]
fn messages_of_assertions() {
    let text = "\
import static org.junit.Assert.*;
import org.junit.jupiter.api.Assertions;
class CTest {
  void a(int x) {
    assertEquals(1, x);
    assertEquals(\"x\", 1, x);
    assertTrue(x > 1);
    Assertions.assertEquals(1, x);
    Assertions.assertEquals(1, x, \"x\");
    assertUnknown(x);
  }
  void b(int x) {
    assertEquals(x, 1);
    assertEquals(x, x);
    assertEquals(\"x\", x, 1);
    Assertions.assertEquals(x, 1);
    Assertions.assertEquals(1, x);
    assertArrayEquals(a, b);
    assertArrayEquals(\"x\", a, b);
  }
}
";
    let rule = "unit-test-assertions-should-include-message";
    assert_eq!(lines(rule, text), [5, 7, 8, 13, 14, 16, 17, 18]);
    assert_eq!(lines("assert-equals-argument-order", text), [13, 15, 16]);
}

#[test]
fn signatures_and_supertypes() {
    let text = "\
import java.util.*;
class C extends ArrayList<String> implements List<String>, Runnable {
  public void run() { }
  void a() throws IllegalStateException, java.io.IOException { }
  void b() throws Unknown, Mine { }
  static class Mine extends RuntimeException { }
  @Override public int size() { return 0; }
  public boolean equals(Object other) { return true; }
  public boolean equals(C other) { return true; }
}
class D extends Unknown { public void run() { } }
";
    let rule = "avoid-unchecked-exceptions-in-signatures";
    assert_eq!(lines(rule, text), [4, 5]);
    assert_eq!(lines("unnecessary-interface-declaration", text), [2]);
    let rule = "missing-override-pmd";
    assert_eq!(lines(rule, text), [3, 8]);
    let fixed = fixed(rule, text);
    assert!(
        fixed.contains("  @Override\n  public void run() { }"),
        "{fixed}"
    );
}

#[test]
fn fields_that_are_not_serializable() {
    let text = "\
import java.io.*;
class C implements Serializable {
  Thread a;
  transient Thread b;
  static Thread c;
  String d;
  Unknown e;
  java.util.List<String> f;
}
class D { Thread a; }
";
    let rule = "non-serializable-class";
    assert_eq!(lines(rule, text), [3]);
}

#[test]
fn references_that_are_compared() {
    let text = "\
class C {
  enum E { A }
  boolean a(String s, String t) { return s == t; }
  boolean b(Object s) { return s == null; }
  public boolean equals(Object s) { return s == this; }
  boolean c(E e, int i) { return e == E.A && i == 1; }
  boolean d(Class<?> k) { return k == C.class; }
  boolean e(Thread t, Thread u) { return t != u; }
  boolean f(Unknown t, Unknown u) { return t != u; }
}
";
    let rule = "compare-objects-with-equals";
    assert_eq!(lines(rule, text), [3, 8]);
    let options = [(
        "types-that-compare-by-reference",
        list(&["java.lang.Thread"]),
    )];
    assert_eq!(lines_with(rule, &options, text), [3]);
}

#[test]
fn arguments_that_do_not_fit() {
    let text = "\
import java.util.*;
class C {
  void a(Object... o) { }
  void b(String[] s, int[] i) { a(s); a((Object[]) s); a((Object) s); a(i); a(s, s); }
  boolean c(List<String> l, Map<Long, String> m) { return l.contains(1) || m.get(1) == null; }
  boolean d(List<String> l, Map<Long, String> m) { return l.contains(\"\") || m.get(1L) == null; }
  boolean e(List<Unknown> l, List r) { return l.contains(1) || r.contains(1); }
  <S, T extends S> boolean f(Set<S> s, T t) { return s.contains(t); }
  <S> List<S> g(S... s) { a(s); return Arrays.<S>asList(s); }
}
";
    let rule = "confusing-argument-to-varargs-method";
    assert_eq!(lines(rule, text), [4, 9]);
    assert_eq!(lines("collection-type-mismatch", text), [5, 5]);
}

#[test]
fn lambdas_that_call_a_method() {
    let text = "\
import java.util.function.*;
class C {
  Function<String, Integer> a = s -> s.length();
  Function<String, String> b = s -> { return s.trim(); };
  Function<String, Integer> c = s -> Integer.valueOf(s);
  Function<String, String> d = s -> own(s);
  Supplier<String> e = () -> toString();
  Function<String, String> f = s -> s.concat(s);
  Function<String, String> g = s -> new C().own(s);
  Function<String, String> h = (String s) -> s.trim();
  Function<String, String> i = s -> other.own(s);
  Function<String, String> j = s -> /* why */ own(s);
  Function<String, String> k = s -> other().own(s);
  Function<String, String> l = s -> unknown(s);
  C other;
  void m() { unknown(s -> own(s)); }
  C other() { return this; }
  String own(String s) { return s; }
}
";
    let rule = "lambda-can-be-method-reference";
    assert_eq!(lines(rule, text), [3, 4, 5, 6, 7, 10, 11, 12]);
    let options = [
        ("ignore-if-may-npe", RawValue::Bool(true)),
        ("ignore-if-receiver-is-method", RawValue::Bool(false)),
    ];
    assert_eq!(lines_with(rule, &options, text), [3, 4, 5, 6, 7, 10, 12]);
    let options = [("ignore-if-receiver-is-method", RawValue::Bool(false))];
    assert_eq!(
        lines_with(rule, &options, text),
        [3, 4, 5, 6, 7, 10, 11, 12, 13]
    );

    let fixed = fixed(rule, text);
    for (line, name) in [
        ("a = String::length;", "a parameter"),
        ("b = String::trim;", "a block"),
        ("d = this::own;", "a method of the class"),
        ("e = this::toString;", "no parameters"),
        // `valueOf` has overloads.
        ("c = s -> Integer.valueOf(s);", "overloads"),
        ("h = (String s) -> s.trim();", "a declared type"),
        // `other` is read when the lambda runs.
        ("i = s -> other.own(s);", "a field"),
        ("j = s -> /* why */ own(s);", "a comment"),
    ] {
        assert!(fixed.contains(line), "{name}: {fixed}");
    }
}

#[test]
fn lambdas_whose_reference_would_be_ambiguous() {
    // `Integer::toString` is both `toString()` and `toString(int)`; a class
    // of the same name hides `String`; the method is of the class around.
    let text = "\
import java.util.function.*;
class C {
  Function<Integer, String> a = i -> i.toString();
  static class String { }
  Function<java.lang.String, Integer> b = s -> s.length();
  class In { Supplier<Object> c = () -> make(); }
  Object make() { return null; }
  Function<Object, Class<?>> d = o -> o.getClass();
}
";
    let rule = "lambda-can-be-method-reference";
    assert_eq!(lines(rule, text), [3, 5, 6, 8]);
    assert_eq!(fixed(rule, text), text);
}

#[test]
fn exceptions_caught_where_they_are_thrown() {
    let text = "\
import java.io.*;
class C {
  void a() { try { throw new FileNotFoundException(); } catch (IOException e) { log(e); } }
  void b() throws Exception { try { throw new IOException(); } catch (IOException e) { throw e; } }
  void c() throws Exception { try { throw new Exception(); } catch (IOException e) { log(e); } }
  void d() { try { run(() -> { throw new IllegalStateException(); }); } catch (RuntimeException e) { log(e); } }
  void e() throws Exception { try { run(null); } catch (RuntimeException e) { throw new Exception(e); } catch (Exception e) { log(e); } }
}
";
    assert_eq!(lines("exception-as-flow-control", text), [3]);
}

#[test]
fn results_that_are_not_used() {
    let text = "\
import java.io.*;
import java.util.*;
class C {
  void a(String s, List<String> l, InputStream in, byte[] b) throws IOException {
    s.trim();
    l.add(s);
    l.size();
    in.read();
    in.read(b);
    in.skip(1);
    l.forEach(x -> x.trim());
    unknown.trim();
    checked();
    getX();
    toString();
    l.stream().map(x -> x);
  }
  @CheckReturnValue int checked() { return 1; }
  int getX() { return 1; }
}
";
    let rule = "unused-return-value";
    assert_eq!(lines(rule, text), [5, 7, 9, 10, 13, 15, 16]);
}

#[test]
fn beans() {
    let text = "\
package shop;
class Item {
  private String name;
  private boolean sold;
  private final int id = 1;
  private transient int cache;
  static int count;
  private int a, b;
  Item(int b) { }
  public Object getName() { return name; }
  public void setName(String name) { }
  public boolean getSold() { return sold; }
  public void setSold(boolean sold) { }
  public int getId() { return id; }
  public int getA() { return a; }
  public void setA(int a) { }
}
@lombok.Data class Order { private String name; }
interface Sold { int LIMIT = 1; }
";
    let rule = "invalid-java-bean";
    assert_eq!(lines(rule, text), [0; 0]);
    let options = [("packages", list(&["shop"]))];
    assert_eq!(lines_with(rule, &options, text), [2, 8, 10, 12]);
    let options = [
        ("packages", list(&["shop"])),
        ("ensure-serialization", RawValue::Bool(true)),
    ];
    assert_eq!(lines_with(rule, &options, text), [2, 2, 8, 10, 12, 18]);
    let options = [("packages", list(&["shop.order"]))];
    assert_eq!(lines_with(rule, &options, text), [0; 0]);
}

#[test]
fn declarations_before_their_time() {
    let text = "\
class C {
  int f;
  int a(int p) { int x = 1; if (p > 1) return 2; return x; }
  int b(int p) { int x = 1; if (p > x) return 2; return x; }
  int c(int p) { int x = make(); if (p > 1) return 2; return x; }
  int d(int p) { int x = f; f = 2; if (p > 1) return 2; return x; }
  int e(int p) { int x = f; for (int i = 0; i < p; i++) if (i > 3) throw new Error(); return x; }
  int g(int p) { int x = 1; run(() -> { return; }); return x; }
  int make() { return f++; }
  void run(Runnable r) { }
}
";
    assert_eq!(lines("premature-declaration", text), [3, 7]);
}

#[test]
fn distances_as_pmd_counts() {
    let text = "\
class C {
  void a() { int x = 1; b(); b(); b(); use(x); }
  void b() { final int x = 1; b(); b(); b(); use(x); }
  void c() { long x = System.nanoTime(); b(); b(); b(); use(x); }
  void d() { int x = 1; int y = 1; int z = 1; int w = 1; use(x); }
  void e() { int x = 1; b(); b(); b(); x = 2; }
  void f() { int x = 1; int y = 1; int z = 1; b(); b(); use(x + y + z); }
  void use(long x) { }
}
";
    let rule = "variable-declaration-usage-distance-pmd";
    assert_eq!(lines(rule, text), [0; 0]);
    let options = [("max-distance", RawValue::Int(3))];
    assert_eq!(lines_with(rule, &options, text), [2]);
}

#[test]
fn resources() {
    let text = "\
import java.io.*;
import javax.servlet.http.HttpServletRequest;
class C {
  void a() throws IOException { InputStream in = open(); in.close(); }
  void b() throws IOException { InputStream in = open(); try { in.read(); } finally { in.close(); } }
  void c() throws IOException { try (InputStream in = open()) { in.read(); } }
  InputStream d() throws IOException { InputStream in = open(); return new BufferedInputStream(in); }
  void e(InputStream p) { InputStream in = new BufferedInputStream(p); }
  void f() { StringWriter w = new StringWriter(); PrintWriter p = new PrintWriter(w); }
  void g() throws IOException { try (InputStream in = open()) { Reader r = new InputStreamReader(in); } }
  void h() throws IOException { InputStream in = open(); try { in = open(); } finally { in.close(); } }
  void i() throws IOException { InputStream in = open(); try { in.read(); } finally { closeQuietly(in); } }
  void j(HttpServletRequest r) throws IOException { Reader in = r.getReader(); }
  void k() { Unknown u = new Unknown(); }
  void l() { InputStream in = mine(); }
  int m() throws IOException { InputStream in = open(); return in == null ? 0 : in.read(); }
  int n() throws IOException { InputStream in = open(); return in.read(); }
  InputStream o() { InputStream in = open(); if (in == null) { in = mine(); } return in; }
  void p() throws IOException { try { n(); } finally { InputStream in = open(); in.close(); } }
  InputStream open() { return null; }
  InputStream mine() { return null; }
}
";
    let rule = "close-resource";
    assert_eq!(lines(rule, text), [4, 10, 11, 12, 15, 17, 19]);
    let options = [
        ("close-targets", list(&["IOUtils.closeQuietly"])),
        ("allowed-resource-method-patterns", list(&["C#mine()"])),
    ];
    assert_eq!(lines_with(rule, &options, text), [4, 10, 11, 13, 17, 19]);
}

#[test]
fn casts_of_what_an_unknown_overload_returns() {
    let text = "\
class C {
  int a(Unknown p) { return (int) Math.abs(p.x()); }
  int b(Unknown p) { return (int) Math.max(1, p.x()); }
  int c(int k) { return (int) Math.max(1, k); }
}
";
    assert_eq!(lines("unnecessary-cast", text), [4]);
}

#[test]
fn casts_that_something_relies_on() {
    let text = "\
class C {
  static class A { private int p; int q; private void f() {} }
  static class B extends A {}
  double a(int i, int j) { return 1 - (double) i / (double) j; }
  int b(B b) { return ((A) b).p + ((A) b).q; }
  void c(B b) { ((A) b).f(); }
}
";
    let rule = "unnecessary-cast";
    let fixed = fixed(rule, text);
    assert!(fixed.contains("1 - (double) i / j;"), "{fixed}");
    assert!(fixed.contains("return ((A) b).p + b.q;"), "{fixed}");
    assert!(fixed.contains("((A) b).f();"), "{fixed}");
}

#[test]
fn initializers_that_undo_what_a_superclass_does() {
    let text = "\
class C extends B {
  int a = 0;
  int b = 0;
  static int c = 0;
  C() { b = 1; }
  @Override void calledByTheConstructorOfB() { a = 1; c = 1; }
}
class D {
  int a = 0;
  void f() { a = 1; }
}
";
    for rule in ["explicit-initialization", "redundant-field-initializer"] {
        assert_eq!(lines(rule, text), [2, 3, 4, 9]);
        let fixable: Vec<bool> = lint(text, &rules(rule, &[]))
            .iter()
            .map(|diagnostic| diagnostic.fix.is_some())
            .collect();
        assert_eq!(fixable, [false, true, true, true]);
    }
}

#[test]
fn a_fix_keeps_comments() {
    let text = "\
class C {
  int a(String t) { return ((String) /* x */ t).length(); }
  int b(String t) { return ((String) t).length(); }
}
";
    let rule = "unnecessary-cast";
    assert_eq!(lines(rule, text), [2, 3]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("((String) /* x */ t).length()"), "{fixed}");
    assert!(fixed.contains("return t.length()"), "{fixed}");
}

#[test]
fn diamonds_the_compiler_cannot_fill_in() {
    let text = "\
class C {
  static class And<T> implements P<T> { And(List<P<? super T>> all) {} }
  static class Entries<K> {}
  <T> P<T> a(P<? super T>[] all) { return new And<T>(copy(all)); }
  <T> P<T> b(List<P<? super T>> all) { return new And<T>(all); }
  <K> Entries<K> c() { return new Entries(); }
  class D<K> extends Unknown<K> { Entries<K> c() { return new Entries(); } }
  <T> Q<T> d(P<T> term, P<T> value) { return new Q<T>(term, value); }
  <T> Q<T> e(P<T> term, int value) { return new Q<T>(term, value); }
}
";
    let rule = "use-diamond-operator";
    assert_eq!(lines(rule, text), [4, 5, 6, 7, 8, 9]);
    let fixable: Vec<bool> = lint(text, &rules(rule, &[]))
        .iter()
        .map(|diagnostic| diagnostic.fix.is_some())
        .collect();
    assert_eq!(fixable, [false, true, true, false, false, true]);
}

#[test]
fn casts_that_keep_two_tokens_apart() {
    let text = "\
class C {
  int a(int x) { return -(int) -x; }
  int b(int x) { return +(int) +x; }
  int c(int x) { return -(int) +x; }
  int d(int x) { return(int) size(); }
  int e(int x) { return -(int) (int) -x; }
  int f(int x) { return 1 -(int) -x; }
  int size() { return 0; }
}
";
    let fixed = fixed("unnecessary-cast", text);
    for line in [
        "a(int x) { return - -x; }",
        "b(int x) { return + +x; }",
        "c(int x) { return -+x; }",
        "d(int x) { return size(); }",
        "f(int x) { return 1 - -x; }",
    ] {
        assert!(fixed.contains(line), "{line}: {fixed}");
    }
    assert!(!fixed.contains("--"), "{fixed}");
}

#[test]
fn lambdas_that_call_a_static_method_on_an_object() {
    let text = "\
import java.util.function.*;
class C {
  Function<String, Integer> a = s -> this.parse(s);
  Function<String, Integer> b = s -> C.parse(s);
  Consumer<Thread> c = t -> t.yield();
  static Integer parse(String s) { return 1; }
}
";
    let rule = "lambda-can-be-method-reference";
    assert_eq!(lines(rule, text), [3, 4, 5]);
    let fixed = fixed(rule, text);
    assert!(fixed.contains("a = C::parse;"), "{fixed}");
    assert!(fixed.contains("b = C::parse;"), "{fixed}");
    assert!(fixed.contains("c = t -> t.yield();"), "{fixed}");
}
