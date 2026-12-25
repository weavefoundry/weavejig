package a;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;
import org.x.Foreign;
import org.x.Gen;
class Diamonds<T> {
  static class Box<E> { Box() { } Box(E e) { } <X> Box(E e, X x) { } }
  static class Two<A, B extends List<A>> { }
  static class NumBox<N extends Number> { NumBox(N n) { } }
  class Inn<Q> { }
  List<String> a = new ArrayList<String>();
  List<String> b = new ArrayList();
  List b1 = new ArrayList();
  List b2 = new ArrayList<String>();
  List<String> c = new ArrayList<>();
  Object d = new ArrayList<String>();
  Object e = new ArrayList();
  Collection<?> f = new ArrayList<String>();
  Collection<? extends Object> g = new ArrayList<String>();
  Collection<Object> h = new ArrayList<Object>(new ArrayList<String>());
  Gen<String> i = new Gen<String>();
  Gen<String> j = new Gen<String>(1, "x");
  Gen<String> k = new Gen();
  Gen<String> l = new Foreign<String>();
  Box<String> m = new Box<String>("a");
  Box<Object> n = new Box<Object>("a");
  Box<String> o = new <Integer>Box<String>("a", 1);
  Box<Integer> p = new Box<Integer>(1);
  Box<Long> q = new Box<Long>(1L);
  Comparator<String> r = new Comparator<String>() { public int compare(String x, String y) { return 0; } };
  Gen<String> s = new Gen<String>() { };
  Diamonds<T>.Inn<String> t = new Inn<String>();
  Diamonds<T>.Inn<String> u = this.new Inn<String>();
  Diamonds<String>.Inn<String> v = new Diamonds<String>().new Inn<String>();
  Two<String, List<String>> w = new Two<String, List<String>>();
  NumBox<Integer> x = new NumBox<Integer>(1);
  NumBox<? extends Number> y = new NumBox<Integer>(1);
  List<String>[] z = new List[1];
  void m(List<String> l, boolean cond, Map<String, List<String>> mp) {
    var a1 = new ArrayList<String>();
    a = new ArrayList<String>();
    this.a = new ArrayList<String>();
    m(new ArrayList<String>(), true, null);
    foreign(new ArrayList<String>());
    Foreign.x(new ArrayList<String>());
    Foreign.x(new Gen<String>());
    new ArrayList<String>();
    new ArrayList<String>().add("x");
    int sz = new ArrayList<String>().size();
    for (String q : new ArrayList<String>()) { }
    List<String> b1 = cond ? new ArrayList<String>() : null;
    List<String> b2 = cond ? new ArrayList<String>() : new LinkedList<String>();
    List<String> b3 = (new ArrayList<String>());
    List<String> b4 = (List<String>) new ArrayList<String>();
    List<List<String>> b5 = new ArrayList<List<String>>();
    Object b6 = (Object) new ArrayList<String>();
    Collections.unmodifiableList(new ArrayList<String>());
    List<String> b7 = Collections.unmodifiableList(new ArrayList<String>());
    mp.put("a", new ArrayList<String>());
    Collections.sort(new ArrayList<String>());
    Objects.requireNonNull(new ArrayList<String>());
    Optional.of(new ArrayList<String>());
    Supplier<List<String>> s1 = () -> new ArrayList<String>();
    Supplier<List<String>> s2 = () -> { return new ArrayList<String>(); };
    Supplier<List<String>> s3 = ArrayList<String>::new;
    mp.computeIfAbsent("a", k -> new ArrayList<String>());
    Callable<String> c1 = new Callable<String>() { public String call() { return null; } };
    FutureTask<String> c2 = new FutureTask<String>(new Callable<String>() { public String call() { return null; } });
    FutureTask<String> c3 = new FutureTask<String>(() -> "");
    new Thread(new FutureTask<String>(c1));
    Object[] arr = { new ArrayList<String>() };
    List<?>[] arr2 = { new ArrayList<String>() };
    List<String>[] arr3 = new List[] { new ArrayList<String>() };
    List<String> l1 = new ArrayList<String>(l);
    List<Object> l2 = new ArrayList<Object>(l);
    List<? extends Object> l3 = new ArrayList<Object>(l);
    Map<String, Integer> hm = new HashMap<String, Integer>(10);
    Map<String, Integer> hm2 = new TreeMap<String, Integer>(new Comparator<String>() { public int compare(String x, String y) { return 0; } });
    synchronized (new ArrayList<String>()) { }
    String str = "" + new ArrayList<String>();
    boolean eq = l.equals(new ArrayList<String>());
    boolean eq2 = l == new ArrayList<String>();
    List<String> sw = switch (1) { case 1 -> new ArrayList<String>(); default -> { yield new ArrayList<String>(); } };
    WeakHashMap<String, String> wm = new WeakHashMap<String, String>() { };
    WeakHashMap<String, String> wm2 = new WeakHashMap<String, String>() { void foo() { } };
    AbstractMap.SimpleEntry<String, Integer> se = new AbstractMap.SimpleEntry<String, Integer>("a", 1);
    Map.Entry<String, Long> se2 = new AbstractMap.SimpleEntry<String, Long>("a", 1L);
    ThreadLocal<String> tl = new ThreadLocal<String>() { protected String initialValue() { return ""; } };
  }
  List<String> ret() { return new ArrayList<String>(); }
  Object ret2() { return new ArrayList<String>(); }
  <E> List<E> ret3() { return new ArrayList<E>(); }
  Gen<T> ret4() { return new Gen<T>(this, 1); }
  <E> Iterator<E> ret5() { return new Iterator<E>() { public boolean hasNext() { return false; } public E next() { return null; } }; }
  Foreign ret6() { return new Gen<T>(); }
  Foreign<T> ret7() { return new Gen(); }
  List<T> ret8() { throw new Gen<T>(); }
  Diamonds() { this(new ArrayList<String>()); }
  Diamonds(List<String> x) { super(); }
  static class Sub extends Diamonds<String> { Sub() { super(new ArrayList<String>()); } Sub(int i) { super(new ArrayList()); } }
  static class Sub2 extends Foreign { Sub2() { super(new ArrayList<String>()); } }
  enum En { A(new ArrayList<String>()); En(List<String> l) { } }
}
