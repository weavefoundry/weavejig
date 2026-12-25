package a;
import java.util.*;
import java.util.function.*;
import org.x.Foreign;
class Boxes {
  Integer I; Long L; Double D; Short S; Byte B; Character C; Float F; Boolean Z; int i; long l; double d; short s; byte b; char c; float f; boolean z; Object o; Number n; String str; List<Integer> li; List<Long> ll; Foreign g; Map<Integer, String> m; Comparable<Integer> cmp;
  void intp(int x) { } void longp(long x) { } void Intp(Integer x) { } void Objp(Object x) { } void Nump(Number x) { } void Longp(Long x) { }
  void ov(int x) { } void ov(Integer x) { }
  void ov2(int x) { } void ov2(Object x) { }
  void ov3(long x) { } void ov3(Integer x) { }
  void va(Object... x) { } void vi(Integer... x) { } void vii(int... x) { }
  <T> void gen(T t) { } <T> T gid(T t) { return t; } <T extends Number> void gn(T t) { } <T> void two(T a, T b) { }
  Boxes(int x) { } Boxes(Object x) { } Boxes() { }
  void a() {
    I = Integer.valueOf(i);
    I = Integer.valueOf(1);
    I = Integer.valueOf(str);
    I = Integer.valueOf("1");
    I = Integer.valueOf(str, 10);
    i = Integer.valueOf(i);
    i = Integer.valueOf(str);
    i = Integer.valueOf(str, 10);
    l = Integer.valueOf(i);
    l = Integer.valueOf(str);
    L = Long.valueOf(i);
    L = Long.valueOf(l);
    L = Long.valueOf(1);
    L = Long.valueOf(1L);
    o = Integer.valueOf(i);
    o = Long.valueOf(i);
    o = Long.valueOf(l);
    n = Integer.valueOf(i);
    n = Long.valueOf(i);
    cmp = Integer.valueOf(i);
    I = Integer.valueOf(I);
    i = I.intValue();
    l = I.intValue();
    l = I.longValue();
    d = I.doubleValue();
    I = I.intValue();
    o = I.intValue();
    o = I.longValue();
    b = I.byteValue();
    s = I.shortValue();
    f = L.floatValue();
    i = L.intValue();
    d = L.doubleValue();
    f = D.floatValue();
    z = Z.booleanValue();
    c = C.charValue();
    i = C.charValue();
    Z = Boolean.valueOf(z);
    Z = Boolean.valueOf(true);
    Z = Boolean.valueOf("true");
    z = Boolean.valueOf(str);
    z = Boolean.valueOf("x");
    C = Character.valueOf('c');
    S = Short.valueOf(s);
    S = Short.valueOf((short) 1);
    B = Byte.valueOf(b);
    F = Float.valueOf(f);
    F = Float.valueOf(1f);
    F = Float.valueOf(i);
    D = Double.valueOf(d);
    D = Double.valueOf(1);
    D = Double.valueOf(1.0);
    D = Double.valueOf(str);
    d = Double.valueOf(str);
    f = Float.valueOf(str);
    l = Long.valueOf(str);
    n = n.intValue();
    i = n.intValue();
    i = Integer.valueOf(i).intValue();
    i = Integer.valueOf(str).intValue();
    l = Integer.valueOf(str).longValue();
    str = "" + Integer.valueOf(i);
    str = "" + I.intValue();
    str = Integer.valueOf(i).toString();
    str = Integer.valueOf(i) + "";
    i = Integer.valueOf(i) + 1;
    i = I.intValue() + 1;
    l = I.longValue() + 1;
    i = Integer.valueOf(i).hashCode();
    z = I.intValue() == i;
    z = I.intValue() == 1;
    z = I.intValue() == I;
    z = I.intValue() == I.intValue();
    z = I == Integer.valueOf(i);
    z = i == Integer.valueOf(i);
    z = o == Integer.valueOf(i);
    z = I.equals(Integer.valueOf(i));
    z = I.equals(I.intValue());
    z = I.intValue() < 3;
    z = I.longValue() < 3;
    z = !Z.booleanValue();
    z = Z.booleanValue() && z;
    if (Z.booleanValue()) { }
    while (Z.booleanValue()) { }
    i = -I.intValue();
    i = (I.intValue());
    I = z ? Integer.valueOf(i) : null;
    I = z ? Integer.valueOf(i) : I;
    I = z ? Integer.valueOf(i) : Integer.valueOf(2);
    i = z ? I.intValue() : 0;
    I = z ? I.intValue() : null;
    o = z ? Integer.valueOf(i) : "";
    o = z ? Integer.valueOf(i) : Long.valueOf(l);
    intp(Integer.valueOf(i));
    longp(Integer.valueOf(i));
    Intp(Integer.valueOf(i));
    Objp(Integer.valueOf(i));
    Nump(Integer.valueOf(i));
    Longp(Long.valueOf(i));
    Longp(Long.valueOf(1L));
    intp(I.intValue());
    longp(I.intValue());
    longp(I.longValue());
    Intp(I.intValue());
    Objp(I.intValue());
    ov(Integer.valueOf(i));
    ov(I.intValue());
    ov2(Integer.valueOf(i));
    ov2(I.intValue());
    ov3(Integer.valueOf(i));
    va(Integer.valueOf(i));
    va(Integer.valueOf(i), "");
    vi(Integer.valueOf(i));
    vii(I.intValue());
    gen(Integer.valueOf(i));
    gen(Long.valueOf(i));
    gen(I.intValue());
    I = gid(Integer.valueOf(i));
    gn(Integer.valueOf(i));
    two(Integer.valueOf(i), "");
    li.add(Integer.valueOf(i));
    li.remove(Integer.valueOf(i));
    li.remove(I.intValue());
    li.contains(Integer.valueOf(i));
    li.indexOf(Integer.valueOf(i));
    m.get(Integer.valueOf(i));
    m.put(Integer.valueOf(i), "");
    g.x(Integer.valueOf(i));
    g.x(I.intValue());
    g.x(I.longValue());
    g.x = Integer.valueOf(i);
    foo(Integer.valueOf(i));
    new Foreign(Integer.valueOf(i));
    new Boxes(Integer.valueOf(i));
    new ArrayList<Integer>(Integer.valueOf(i));
    String.format("%d", Integer.valueOf(i));
    String.valueOf(Integer.valueOf(i));
    Arrays.asList(Integer.valueOf(i));
    Arrays.asList(Integer.valueOf(i), Long.valueOf(l));
    li.get(0).intValue();
    i = li.get(0).intValue();
    i = li.get(I.intValue());
    l = ll.get(0).longValue();
    i = o.intValue();
    i = g.y().intValue();
    i = g.i.intValue();
    i = ((Integer) o).intValue();
    i = ((Number) o).intValue();
    I = (Integer) Integer.valueOf(i);
    o = (Object) Integer.valueOf(i);
    i = (int) I.intValue();
    l = (long) I.intValue();
    int[] arr = { Integer.valueOf(i), I.intValue() };
    Integer[] arr2 = { Integer.valueOf(i), I.intValue() };
    Object[] arr3 = { Integer.valueOf(i), I.intValue(), Long.valueOf(i) };
    i = arr[I.intValue()];
    var v = Integer.valueOf(i);
    var w = I.intValue();
    Integer q = Integer.valueOf(i);
    final int r = I.intValue();
    for (int k = I.intValue(); k < I.intValue(); k++) { }
    switch (I.intValue()) { case 1: }
    switch (Integer.valueOf(i)) { case 1: }
    synchronized (Integer.valueOf(i)) { }
    Supplier<Integer> s1 = () -> Integer.valueOf(i);
    Supplier<Integer> s2 = () -> I.intValue();
    Supplier<Object> s3 = () -> Integer.valueOf(i);
    li.stream().map(x -> x.intValue());
    li.stream().mapToInt(x -> x.intValue());
    li.stream().mapToInt(Integer::intValue);
    li.stream().map(x -> Integer.valueOf(x));
    li.stream().map(x -> Integer.valueOf(1));
    li.sort((x, y) -> Integer.valueOf(x).compareTo(Integer.valueOf(y)));
    I += Integer.valueOf(i);
    i += I.intValue();
    l += I.longValue();
    Integer.valueOf(i);
    I = new Integer(i);
    i = new Integer(i);
    i = new Integer(i).intValue();
    I = Integer.valueOf('c');
    I = Integer.valueOf(c);
    I = Integer.valueOf(s);
    o = Integer.valueOf(s);
    o = Integer.valueOf('c');
    n = Integer.valueOf(b);
    L = Long.valueOf(I);
    L = Long.valueOf(I.intValue());
    l = Long.valueOf(I);
    l = Long.valueOf(i);
    d = Double.valueOf(i);
    l = Long.valueOf(l).longValue();
    l = L.longValue();
    i = I.shortValue();
    i = (short) I.intValue();
    l = S.longValue();
    i = B.intValue();
    assert Z.booleanValue();
  }
  Integer r1() { return Integer.valueOf(i); }
  int r2() { return Integer.valueOf(i); }
  int r3() { return I.intValue(); }
  Object r4() { return Integer.valueOf(i); }
  long r5() { return I.intValue(); }
  long r6() { return I.longValue(); }
  Integer r7() { return I.intValue(); }
  Long r8() { return Long.valueOf(i); }
  Object r9() { return I.intValue(); }
  int r10() { return Integer.valueOf(str); }
  <T> T r11() { return (T) Integer.valueOf(i); }
  boolean r12() { return Boolean.valueOf(str); }
  Boxes(String x) { this(Integer.valueOf(x)); }
  @interface An { int x(); }
}
