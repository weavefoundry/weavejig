package a;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.function.*;
import org.x.Foreign;
class EnumUses {
  enum Color { RED, GREEN { }; boolean me(Color o) { return equals(o); } boolean me2(Color o) { return this.equals(o); } }
  Color c, d; Foreign f; TimeUnit u; Object o; Enum<?> e; Enum<Color> ec; Map<Color, Color> m; Comparable<Color> cc;
  <E extends Enum<E>> boolean gen(E a, E b) { return a.equals(b); }
  <E extends Color> boolean gen2(E a, E b) { return a.equals(b); }
  boolean a() {
    boolean b;
    b = c.equals(d);
    b = c.equals(Color.RED);
    b = Color.RED.equals(c);
    b = Color.RED.equals(o);
    b = o.equals(Color.RED);
    b = f.equals(Color.RED);
    b = Color.RED.equals(f);
    b = f.get().equals(Color.RED);
    b = Color.RED.equals(null);
    b = !c.equals(d);
    b = u.equals(TimeUnit.DAYS);
    b = f.x.equals(f.y);
    b = f.x.equals(TimeUnit.DAYS);
    b = Objects.equals(c, d);
    b = e.equals(c);
    b = ec.equals(c);
    b = c.equals(e);
    b = m.get(c).equals(d);
    b = d.equals(m.get(c));
    b = cc.equals(d);
    b = d.equals(cc);
    b = (c).equals(d);
    b = c.name().equals("");
    b = c.toString().equals(d.toString());
    b = "x".equals(c);
    b = m.values().stream().anyMatch(x -> x.equals(Color.RED));
    b = m.values().stream().anyMatch(Color.RED::equals);
    b = c.getDeclaringClass().equals(d.getDeclaringClass());
    b = c.equals(1);
    b = Color.valueOf("A").equals(d);
    b = c.compareTo(d) == 0;
    b = f.equals(TimeUnit.DAYS);
    b = this.equals(c);
    b = equals(c);
    b = c == d;
    b = c.equals(d, 1);
    b = c.equals();
    b = c.equals("x");
    b = c.equals(u);
    b = Thread.State.NEW.equals(o);
    b = Foreign.X.equals(Color.RED);
    b = Foreign.X.equals(Foreign.Y);
    return b;
  }
}
class Coll<K> {
  enum Color { RED }
  Map<Color, String> a = new HashMap<>();
  Map<Color, String> b = new HashMap<Color, String>();
  HashMap<Color, String> c = new HashMap<>(10);
  Set<Color> d = new HashSet<>();
  Set<Color> e = new TreeSet<>();
  Set<Color> f = new LinkedHashSet<>();
  Map<Color, String> g = new LinkedHashMap<>();
  Map<Color, String> h = new TreeMap<>();
  Map<String, Color> i = new HashMap<>();
  Collection<Color> j = new HashSet<>();
  Object k = new HashSet<Color>();
  Set<TimeUnit> l = new HashSet<>();
  Set<?> m = new HashSet<Color>();
  Map<Color, String> n = new java.util.concurrent.ConcurrentHashMap<>();
  Map<Color, String> o = new HashMap<>() { };
  Set<Color> p = new HashSet<>(d);
  Set q = new HashSet();
  Set<Color> r = new HashSet();
  Map<Color, String> s = new EnumMap<>(Color.class);
  Set<Color> t() { return new HashSet<>(); }
  Set<Color> u = Collections.synchronizedSet(new HashSet<>());
  Set<Color> v = Collections.unmodifiableSet(new HashSet<>(Arrays.asList(Color.RED)));
  Map<Color, Set<Color>> w = new HashMap<>();
  void x() { w.computeIfAbsent(Color.RED, z -> new HashSet<>()).add(Color.RED); y(new HashSet<>()); y2(new HashMap<>()); a = new HashMap<>(); this.a = new HashMap<>(); var z = new HashSet<Color>(); var z1 = new HashSet<>(d); Supplier<Set<Color>> s = HashSet::new; Supplier<Set<Color>> s1 = () -> new HashSet<>(); Set<Color> q = true ? new HashSet<>() : null; }
  void y(Set<Color> s) { }
  <V> void y2(Map<Color, V> s) { }
  <E extends Enum<E>> Set<E> en() { return new HashSet<>(); }
  <E extends Enum<E>> Set<E> en2() { return new HashSet<E>(); }
  <E extends Color> Set<E> en3() { return new HashSet<E>(); }
  Set<? extends Color> aa = new HashSet<Color>();
  Set<Enum<?>> ab = new HashSet<Enum<?>>();
  static class Sub extends HashSet<Color> { } Object ac = new Sub();
  Set<Color> ad = new java.util.HashSet<>();
  Object ae = new HashSet<Color[]>();
  List<Color> af = new ArrayList<>(new HashSet<>(d));
}
