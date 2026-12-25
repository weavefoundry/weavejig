package a;
import java.util.*;
import java.util.function.*;
import org.x.Foreign;
class Casts2<T, N extends Number> extends Base {
  Integer I; Long L; Double D; Short S; Character C; int i; long l; double d; short s; byte b; char c; float f; boolean z; Object o; Number n; String str; CharSequence cs; List<Integer> li; List raw; List<String> ls; ArrayList<String> al; Foreign g; T t; N nn; int[] ia; Object[] oa; String[] sa; Collection<String> co; ArrayList<Integer> ali; Sub sub; Base base; char[] ca;
  int hid;
  static class Base2 { int h; void p(Object o) { } } static class Sub extends Base2 { int h; void p(String o) { } void q() { } }
  void a() throws Exception {
    str = "" + (Object) i;
    str = "" + (Integer) i;
    str = "" + (Object) ca;
    str = "" + (CharSequence) str;
    str = "" + (Object) null;
    str = "" + (int) s;
    str = "" + (double) i;
    str = "" + (int) I;
    str = (Object) str + "";
    str += (Object) str;
    str += (int) c;
    str += (int) i;
    str += (long) i;
    z = (double) i == l;
    z = (double) l == i;
    z = (float) i == i;
    z = (double) l < l;
    z = (double) i < 0.5;
    z = (double) f == 0.1;
    z = (float) d == f;
    z = (int) c == c;
    z = (long) I == l;
    z = (long) I == L;
    z = (long) i == L;
    z = (Long) l == L;
    z = (Object) str != null;
    z = (Object) g == o;
    z = (Object) i == o;
    z = (Object) I == o;
    z = (Object) str == I;
    z = (Object) str == str;
    i += (double) i;
    i *= (double) i;
    i /= (double) i;
    i += (float) i;
    i += (Integer) i;
    i += (int) I;
    l += (int) I;
    l += (double) i;
    l <<= (long) i;
    l >>= (int) c;
    i |= (int) b;
    i |= (long) b;
    s += (int) s;
    s += (int) c;
    l = (int) I + 1;
    l = (long) I + 1;
    l = (long) I + l;
    l = (Integer) I + 1;
    l = (Integer) i + 1;
    l = (Integer) i + 1L;
    d = (double) l + d;
    d = (float) i + d;
    d = (long) i + d;
    d = (double) i * f;
    d = (double) f * i;
    f = (float) i * f;
    f = (float) i / i;
    d = (double) L / 2;
    d = (double) (i + 1) / d;
    d = 1 / (double) (i + 1);
    d = 1.0 / (double) (i + 1);
    d = Math.sqrt((double) i) + (double) i;
    d = -(double) i;
    d = +(double) i;
    d = -(double) f;
    i = -(int) b;
    i = -(int) I;
    i = -(Integer) I;
    ((List) ls).add(1);
    ((Collection<Integer>) li).remove(1);
    ((Collection<Integer>) ali).remove(I);
    ((List<Integer>) ali).remove(I);
    ((List) ls).size();
    ((List<?>) ls).size();
    ((List<? extends Object>) ls).get(0);
    ((Object) ls).hashCode();
    ((Object) ls).getClass();
    ((Object) this).getClass();
    ((Object) this).equals(o);
    ((Object) this).toString();
    ((CharSequence) str).chars();
    ((Base2) sub).p("");
    ((Base2) sub).p(o);
    ((Base2) sub).p(null);
    i = ((Base2) sub).h;
    ((Base2) sub).h = 1;
    ((Sub) sub).q();
    ((Base) this).foo();
    ((Base) this).a();
    ((AutoCloseable) null).close();
    ((String) null).length();
    ((Object) g).hashCode();
    ((Object[]) sa)[0] = 1;
    o = ((Object[]) sa)[0];
    i = ((Object[]) sa).length;
    ((Runnable) () -> { }).run();
    ((T) t).hashCode();
    ((Object) t).hashCode();
    ((Number) nn).intValue();
    ((Comparable<String>) str).compareTo("");
    ((Comparable) str).compareTo(o);
    ((List<String>) co).get(0);
    ((Iterable<String>) ls).forEach(null);
    ((Object) str).toString().length();
    ((CharSequence) str).toString().length();
    str = ((Supplier<String>) () -> "").get();
    Runnable r = ((Object) str)::toString;
    Supplier<String> su = ((String) str)::toString;
    z = (Object) str instanceof String;
    z = (Object) str instanceof Integer;
    z = (String) str instanceof String;
    switch ((Object) str) { case String q -> { } default -> { } }
    switch ((CharSequence) str) { default -> { } }
    switch ((char) c) { case 'a': }
    switch ((int) b) { case 200: }
    switch ((int) I) { case 200: }
    synchronized ((Object) g) { }
    assert (boolean) z : (Object) str;
    assert z : (String) str;
    throw (Exception) new IllegalStateException();
  }
  void c() throws Exception {
    for (Object x : (Object[]) sa) { }
    for (Object x : (Collection<String>) ls) { }
    for (Object x : (Iterable<String>) ls) { }
    for (Object x : (Iterable<? extends Object>) ls) { }
    for (String x : (Iterable<? extends String>) ls) { }
    for (var x : (Iterable<String>) ls) { }
    for (long x : (long[]) null) { }
    for (int k = (int) c; k < (int) c; k += (int) c) { }
    for (long k = (long) i; k < (long) i; k += (long) i) { }
    try (AutoCloseable q = (AutoCloseable) new java.io.StringReader("")) { }
    var x1 = (Integer) i;
    var x2 = (List<String>) al;
    var x3 = (Object) null;
    var x4 = (Runnable) () -> { };
    var x5 = z ? (Object) str : "";
    o = switch (i) { case 1 -> (Object) str; default -> (String) str; };
    l = switch (i) { case 1 -> (long) i; default -> { yield (long) l; } };
    l = (long) (i);
    l = (long) (i + 1);
    l = (long) (i * 2) + 1;
    l = ((long) i);
    l = ((long) i) * l;
    l = (((long) i)) + l;
    Comparator<String> cmp = (Comparator<String>) (x, y) -> 0;
    Comparator<String> cmp2 = (Comparator<String> & java.io.Serializable) (x, y) -> 0;
    Comparator cmp3 = (Comparator<String>) (x, y) -> 0;
    Comparator<? super String> cmp4 = (Comparator<String>) (x, y) -> 0;
    Comparator<? super String> cmp5 = (Comparator<Object>) (x, y) -> 0;
    run((Runnable) () -> { }); run2((Runnable) () -> { }); run2((Callable2<String>) () -> { return ""; }); run3((Runnable) () -> { }); run3((Runnable) this::foo);
    g.x((Runnable) () -> { });
    ls.forEach((Consumer<String>) x -> { }); ls.forEach((Consumer<Object>) x -> { }); ls.forEach((Consumer<? super String>) x -> { });
    li.toArray((Integer[]) new Integer[0]); li.toArray((Object[]) new Integer[0]);
    li.set((int) c, (Integer) 1); ls.get((int) c); ls.get((int) l); ls.get((int) i);
    Class<String> k1 = (Class<String>) (Class<?>) str.getClass(); Class<?> k2 = (Class<?>) str.getClass(); Class<? extends String> k3 = (Class<? extends String>) str.getClass();
    List<Object> lo = (List<Object>) (List) ls; List<String> em = (List<String>) Collections.EMPTY_LIST; List<String> em2 = (List<String>) Collections.<String>emptyList(); List<String> em3 = (List<String>) Collections.emptyList(); T[] ta = (T[]) new Object[1]; T[] tb = (T[]) ta; List<T>[] lt = (List<T>[]) new List[1]; List<T>[] lt2 = (List<T>[]) new List<?>[1];
    byte by = (byte) 'a'; byte by2 = (byte) (b + 1); short sh = (short) b; char ch = (char) b; char ch2 = (char) c; int in = (int) 1L; int in2 = (int) 1.0; long lo2 = (long) 1.0; float fl = (float) 1.0; double db = (double) 1.0f; float fl2 = (float) 1;
    Integer I2 = (Integer) (int) i; Object o3 = (Object) (int) c; Long L2 = (long) (Integer) i; Comparable<Integer> cc = (Integer) i; Comparable<Integer> cd = (Comparable<Integer>) i; double dd = (Integer) i; double de = (double) I; double df = (double) (Integer) o; int dg = (Integer) o; int dh = (int) o; int di = (int) (Integer) o;
    Map<String, String> m = (Map<String, String>) new HashMap(); Map<String, String> m2 = (Map<String, String>) new HashMap<String, String>(); Map<String, String> m3 = (Map) new HashMap<String, String>(); Map<String, String> m4 = (Map) raw2(); Map m5 = (Map) raw2(); Map m6 = (HashMap) raw2(); Properties pr = (Properties) System.getProperties().clone();
    String sx = (String) gen("x"); String sy = (String) gen(null); Object sz = (String) gen(null); String sw = (String) this.<String>gen("x"); Integer sv = (Integer) Collections.max(li); Integer su = (Integer) li.stream().max(null).get(); String fs = (String) new Foreign().x(); Object fo = (Object) new Foreign().x();
  }
  HashMap raw2() { return null; } <U> U gen(U u) { return u; }
  void run(Runnable r) { } void run2(Runnable r) { } void run2(Callable2<?> r) { } <Q> void run3(Q r) { }
  interface Callable2<V> { V call() throws Exception; }
  long r1() { return z ? (long) i : 0L; }
  long r2() { return z ? (long) i : 0; }
  Object r3() { return (Object) (z ? "" : ""); }
}
