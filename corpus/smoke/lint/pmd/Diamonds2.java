package a;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;
import java.util.stream.*;
import org.x.Foreign;
class Diamonds2<T> {
  interface Src<X> { X get(); }
  interface Fn<A, B> { B ap(A a); }
  static <X> X id(X x) { return x; }
  static <X> X run(Supplier<X> x) { return null; }
  static <X> void run2(Supplier<X> x) { }
  static void run3(Supplier<List<String>> x) { }
  static <X extends Comparable<X>> void cmp(X x) { }
  static <X extends List<String>> void bnd(X x) { }
  static <X> void two(List<X> a, List<X> b) { }
  static void ob(Object o) { }
  static void va(Object... o) { }
  static void vl(List<String>... o) { }
  static void ov(List<String> l) { }
  static void ov(Set<String> l) { }
  static void ov2(Object l) { }
  static void ov2(List<String> l) { }
  static void raw(List l) { }
  static void wild(List<?> l) { }
  static void sup(List<? super Integer> l) { }
  static void ext(List<? extends Number> l) { }
  void m(List<String> l, Foreign f) {
    Src<List<String>> a = () -> new ArrayList<String>();
    Fn<String, List<String>> b = x -> new ArrayList<String>();
    Supplier<ArrayList<String>> c = () -> new ArrayList<String>();
    Supplier<Object> d = () -> new ArrayList<String>();
    Supplier<?> e = () -> new ArrayList<String>();
    Function<String, List<String>> g = x -> { return new ArrayList<String>(); };
    id(new ArrayList<String>());
    List<String> h = id(new ArrayList<String>());
    run(() -> new ArrayList<String>());
    List<String> i = run(() -> new ArrayList<String>());
    run2(() -> new ArrayList<String>());
    run3(() -> new ArrayList<String>());
    cmp(new ArrayList<String>());
    bnd(new ArrayList<String>());
    two(new ArrayList<String>(), new ArrayList<String>());
    two(l, new ArrayList<String>());
    ob(new ArrayList<String>());
    va(new ArrayList<String>());
    va(1, new ArrayList<String>());
    vl(new ArrayList<String>());
    ov(new ArrayList<String>());
    ov(new HashSet<String>());
    ov2(new ArrayList<String>());
    raw(new ArrayList<String>());
    raw(new ArrayList());
    wild(new ArrayList<String>());
    sup(new ArrayList<Integer>());
    ext(new ArrayList<Integer>());
    f.x(new ArrayList<String>());
    f.x = new ArrayList<String>();
    ob(f.x(new ArrayList<String>()));
    new Foreign(new ArrayList<String>());
    new Foreign<String>(new ArrayList<String>());
    Stream.of(new ArrayList<String>());
    Stream.generate(() -> new ArrayList<String>());
    l.stream().map(x -> new ArrayList<String>());
    l.stream().collect(Collectors.toCollection(() -> new ArrayList<String>()));
    TreeMap<String, List<String>> tm = l.stream().collect(Collectors.groupingBy(x -> x, () -> new TreeMap<String, List<String>>(), Collectors.toList()));
    l.stream().forEach(x -> new ArrayList<String>());
    CompletableFuture.supplyAsync(() -> new ArrayList<String>());
    ExecutorService ex = null; ex.submit(() -> new ArrayList<String>());
    ex.submit(new Callable<String>() { public String call() { return ""; } });
    ex.submit(new FutureTask<String>(null));
    ex.invokeAll(new ArrayList<Callable<String>>());
    Collections.sort(l, new Comparator<String>() { public int compare(String x, String y) { return 0; } });
    l.sort(new Comparator<String>() { public int compare(String x, String y) { return 0; } });
    new TreeSet<String>(new Comparator<String>() { public int compare(String x, String y) { return 0; } });
    new Thread(new Runnable() { public void run() { new ArrayList<String>(l); } });
    Iterable<T> it = new Iterable<T>() { public Iterator<T> iterator() { return new Iterator<T>() { public T next() { return null; } public boolean hasNext() { return false; } }; } };
    Collections.addAll(new ArrayList<String>(), "a");
    Collections.max(new ArrayList<Integer>());
    List<Integer> mx = new ArrayList<Integer>(Collections.max(new ArrayList<Integer>()));
    Arrays.asList(new ArrayList<String>(), null);
    Map<String, ?> wm = new HashMap<String, Integer>();
    Map<?, ?> wm2 = new HashMap<String, Integer>();
    Collection<T> ct = new ArrayList<T>((Collection<T>) null);
    AtomicRef<String> ar = new AtomicRef<String>("a") { };
    ob(new Holder<String>("x", 1));
    ob(new Holder<Object>("x", 1));
    ob(new Holder<CharSequence>("x", 1));
    Holder<Object> ho = new Holder<Object>("x", 1);
    Object ho2 = new Holder<Object>("x", 1);
    Holder<?> ho3 = new Holder<Object>("x", 1);
    ob(new ArrayList<Object>(l));
    ob(new ArrayList<Object>());
    ob(new HashMap<String, Object>());
    assert l != null : new ArrayList<String>();
    throw new Ex<String>();
  }
  static class Holder<H> { Holder(H h, int i) { } }
  static class AtomicRef<H> { AtomicRef(H h) { } }
  static class Ex<X> extends RuntimeException { }
  static abstract class Abs<X> { Abs(X x) { } protected Abs() { } abstract void foo(X x); }
  Abs<String> a1 = new Abs<String>() { void foo(String s) { } };
  Abs<String> a2 = new Abs<String>("x") { void foo(String s) { } };
  Abs<String> a3 = new Abs<String>("x") { void foo(String s) { } private void bar() { } public void baz() { } };
  Abs<? extends Object> a4 = new Abs<String>("x") { void foo(String s) { } };
  Object a5 = new Abs<String>() { void foo(String s) { } };
  Abs<T> a6 = new Abs<T>() { void foo(T s) { } };
  static class S extends Abs<String> { S() { super("x"); } void foo(String s) { ob(new Abs<String>() { void foo(String x) { } }); } }
  Abs<Foreign> a7 = new Abs<Foreign>() { void foo(Foreign s) { } };
  Abs<List<Foreign.Y>> a8 = new Abs<List<Foreign.Y>>() { void foo(List<Foreign.Y> s) { } };
  Comparator<Foreign> a9 = new Comparator<Foreign>() { public int compare(Foreign s, Foreign t) { return 0; } };
}
