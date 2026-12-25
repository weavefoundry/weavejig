package a;
import java.util.*;
import java.util.function.*;
import org.x.Foreign;
class Casts<T, N extends Number> {
  Integer I; Long L; Double D; Short S; Character C; int i; long l; double d; short s; byte b; char c; float f; boolean z; Object o; Number n; String str; CharSequence cs; List<Integer> li; List raw; List<String> ls; ArrayList<String> al; Foreign g; T t; N nn; int[] ia; Object[] oa; String[] sa; Collection<String> co;
  void intp(int x) { } void longp(long x) { } void Intp(Integer x) { } void Objp(Object x) { } void Longp(Long x) { } void Listp(List<String> x) { }
  void ov(int x) { } void ov(long x) { } void ov(Object x) { }
  void ov2(String x) { } void ov2(Object x) { }
  void va(Object... x) { } void vs(String... x) { }
  <U> void gen(U t) { } <U> U gid(U t) { return t; } <U> List<U> glist(U t) { return null; }
  Casts(int x) { } Casts(Object x) { } Casts() { }
  void a() {
    o = (Object) str;
    o = (String) str;
    o = (String) o;
    str = (String) o;
    str = (String) str;
    cs = (CharSequence) str;
    o = (CharSequence) str;
    co = (Collection<String>) al;
    co = (List<String>) al;
    ls = (List<String>) raw;
    raw = (List) ls;
    o = (List) ls;
    o = (List<String>) ls;
    ls = (List<String>) al;
    ls = (List) al;
    l = (long) i;
    l = (long) 2;
    l = (long) l;
    l = (long) d;
    l = (int) l;
    i = (int) i;
    i = (int) c;
    i = (int) l;
    i = (int) s;
    i = (short) s;
    i = (byte) s;
    i = (char) i;
    d = (double) i;
    d = (double) f;
    d = (float) d;
    d = (float) i;
    d = (long) i;
    f = (float) i;
    f = (float) l;
    c = (char) 65;
    b = (byte) 1;
    s = (short) 1;
    b = (byte) i;
    I = (Integer) 1;
    I = (Integer) i;
    I = (int) i;
    I = (int) I;
    L = (long) i;
    L = (long) 1;
    L = (Long) 1L;
    L = (Long) l;
    o = (Integer) 3;
    o = (Integer) i;
    o = (int) i;
    o = (long) i;
    o = (long) 3;
    o = (Object) 3;
    o = (Object) i;
    i = (int) I;
    i = (Integer) I;
    i = (Integer) i;
    l = (int) I;
    l = (Integer) I;
    l = (long) I;
    n = (Number) I;
    n = (Integer) I;
    n = (Number) i;
    n = (double) i;
    o = (T) o;
    o = (T) t;
    t = (T) o;
    t = (T) t;
    n = (Number) nn;
    n = (N) nn;
    n = (N) n;
    d = (double) i / 2;
    d = (double) i / d;
    d = i / (double) d;
    d = (double) i / (double) l;
    l = (long) i * 2;
    l = (long) i * 2L;
    l = (long) i * l;
    l = (long) i + (long) 1;
    l = 1 + (long) i;
    i = (int) s + 1;
    i = (int) c - '0';
    i = (int) i + 1;
    i = (int) c;
    i = (int) c + c;
    i = (int) s << 2;
    l = (long) i << 2;
    l = 1L << (long) i;
    l = 1L << (int) l;
    i = 1 << (int) c;
    l = (long) i & 0xff;
    l = (long) i & 0xffL;
    str = "" + (int) c;
    str = "" + (int) i;
    str = "" + (Object) str;
    str = "" + (String) str;
    str = "" + (long) i;
    str = "" + (char) i;
    z = (int) c == 1;
    z = (long) i == 1;
    z = (long) i == l;
    z = (long) i < l;
    z = (Object) str == o;
    z = (Object) str == (Object) I;
    z = str == (Object) str;
    z = I == (int) i;
    z = (int) I == i;
    z = (int) I == I;
    z = (int) I == (int) I;
    z = (int) I < 2;
    z = (boolean) z;
    z = !(boolean) z;
    z = (Boolean) z && z;
    z = (boolean) (Boolean) o;
    i = -(int) c;
    i = ~(int) c;
    l = -(long) i;
    i = -(int) i;
    l += (long) i;
    i += (int) l;
    i += (int) c;
    i += (long) i;
    i += (int) i;
    f *= (double) f;
    ia[(int) c] = 1;
    ia[(int) i] = (int) c;
    ia[(int) l] = (int) c;
    ia[0] = (int) 1;
    ((Object) str).toString();
    ((String) str).length();
    ((String) o).length();
    ((List<String>) al).size();
    ((Collection<String>) al).size();
    ((List<String>) ls).size();
    ((Integer) i).toString();
    ((Integer) I).toString();
    ((Object) i).toString();
    ((Casts) this).a();
    ((Casts<T, N>) this).i = 2;
    i = ((Casts<T, N>) this).i;
    i = ((int[]) ia).length;
    i = ((int[]) ia)[0];
    i = ((int[]) o)[0];
    o = z ? (Object) str : I;
    o = z ? (Object) str : null;
    o = z ? str : (Object) I;
    o = z ? (String) str : null;
    I = z ? (Integer) 1 : null;
    I = z ? (Integer) i : null;
    l = z ? (long) i : 0;
    l = z ? (long) i : 0L;
    l = z ? (long) i : l;
    o = z ? (long) i : l;
    o = z ? (int) I : l;
    if ((boolean) z) { }
    if ((Boolean) z) { }
    if ((Boolean) o) { }
    while ((boolean) z) { }
    switch ((int) c) { case 1: }
    switch ((int) i) { case 1: }
    switch ((String) str) { case "": }
    for (String x : (List<String>) al) { }
    for (String x : (List<String>) ls) { }
    for (String x : (List<String>) raw) { }
    for (Object x : (List) ls) { }
    synchronized ((Object) str) { }
    Object v1 = (Object) str;
    var v2 = (Object) str;
    var v3 = (String) str;
    var v4 = (long) i;
    var v5 = (int) i;
    int[] arr = { (int) 1, (int) c, (int) l, (byte) 1 };
    long[] arr2 = { (long) 1, (long) i, i };
    Object[] arr3 = { (Object) 1, (Object) str, (long) 1, (Integer) 1 };
    int[] arr4 = new int[(int) i];
    int[] arr5 = new int[(int) c];
    arr5 = (int[]) arr5.clone();
    arr5 = (int[]) o;
    oa = (Object[]) sa;
    sa = (String[]) sa;
    sa = (String[]) null;
    str = (String) null;
    o = (Object) null;
    o = (String) null;
    I = (Integer) null;
    Runnable r = (Runnable) () -> { };
    o = (Runnable) () -> { };
    Function<String, String> fn = (Function<String, String>) String::trim;
    Function<String, Object> fo = (Function<String, Object>) x -> x;
    Supplier<Object> su = () -> (Object) str;
    Supplier<Object> su2 = () -> (Integer) 1;
    Supplier<Long> su3 = () -> (long) 1;
    Supplier<Long> su4 = () -> (long) l;
    str = (String) ls.get(0);
    o = (Object) ls.get(0);
    str = (String) raw.get(0);
    o = (String) (o);
    o = ((String) (str));
    o = (Object & Runnable) o;
    o = (Object) (o);
    o = (Object) new Object();
    o = (Foreign) o;
    o = (Foreign) g;
    o = (Object) g;
    o = (Object) g.x();
    str = (String) g.x();
    g = (Foreign) g;
    g.x((Object) str);
    g.x((String) str);
    g.x((int) i);
    g.x((long) i);
    throw (RuntimeException) new IllegalStateException();
  }
  void b() {
    intp((int) i); intp((int) c); intp((int) l); intp((byte) 1); intp((int) I);
    longp((long) i); longp((long) l); longp((int) l); longp((long) 1);
    Intp((Integer) i); Intp((int) i); Intp((Integer) 1); Intp((int) I);
    Objp((Object) str); Objp((Object) i); Objp((Integer) i); Objp((long) i); Objp((String) str);
    Longp((long) i); Longp((Long) l);
    Listp((List<String>) al); Listp((List) al); Listp((List<String>) raw);
    ov((int) c); ov((long) i); ov((long) l); ov((Object) i); ov((Object) str); ov((Integer) i); ov((int) I);
    ov2((String) str); ov2((Object) str); ov2((Object) i); ov2((String) null); ov2((String) o); ov2((Object) null);
    va((Object) str); va((Object[]) sa); va((Object) sa); va((Object[]) oa); va((Object) null); va((Object[]) null); va((Integer) 1, (Object) str); va((Object) oa);
    vs((String) str); vs((String[]) sa); vs((String) null);
    gen((Object) str); gen((String) str); gen((int) i); gen((long) i); gen((Object) i);
    o = gid((Object) str); str = gid((String) str); List<Object> q = glist((Object) str); List<String> q2 = glist((String) str); List<Object> q3 = Arrays.asList((Object) str); List<Object> q4 = Arrays.asList((Object) str, str);
    Arrays.asList((Object) str); Arrays.asList((String) str); Arrays.asList((long) 1, 2L);
    new Casts((int) c); new Casts((int) i); new Casts((Object) i); new Casts((Object) str); new Casts((String) str);
    li.remove((Integer) i); li.remove((Object) i); li.remove((int) i); li.remove((int) I); li.remove((Object) I); li.add((Integer) i); li.add((int) i); li.contains((Integer) i); li.contains((Object) i);
    String.valueOf((Object) str); String.valueOf((int) c); String.valueOf((Object) null); String.valueOf((long) i); String.valueOf((int) i);
    String.format("", (Object) str); String.format("", (Object[]) sa); String.format("", (int) c); String.format("", (int) i); String.format("", (Object) i);
    Math.max((long) i, l); Math.max((int) i, i); Math.max((double) i, 1); Math.max(l, (long) i); Math.abs((double) i); Math.sqrt((double) i); Math.round((float) i); Math.round((double) f);
    ls.stream().map(x -> (Object) x).toArray(); ls.stream().map(x -> (String) x).toArray(); ls.stream().filter(x -> (boolean) z).toArray(); ls.stream().mapToLong(x -> (long) x.length()).sum(); ls.stream().mapToLong(x -> (long) l).sum();
    System.out.println((Object) str); System.out.println((int) c); System.out.println((String) str); System.out.println((long) i); System.out.println((char) i);
    foo((int) i); foo((Object) str); foo((String) str); new Foreign((int) i); new Foreign((Object) str);
    sbs().append((int) c); sbs().append((char) i); sbs().append((Object) str); sbs().append((String) str); sbs().append((CharSequence) str); sbs().append((char) c); sbs().append((long) i);
  }
  StringBuilder sbs() { return null; }
  Object r1() { return (Object) str; }
  long r2() { return (long) i; }
  long r3() { return (long) d; }
  Long r4() { return (long) i; }
  Object r5() { return (long) i; }
  Object r6() { return (Long) l; }
  <V> V r7() { return (V) o; }
  <V extends String> V r8(V v) { return (V) v; }
  Collection<String> r9() { return (Collection<String>) al; }
  List<Object> r10() { return (List<Object>) (List<?>) al; }
  List<? extends Object> r11() { return (List<? extends Object>) al; }
  Casts<T, N> r12() { return (Casts<T, N>) this; }
  Object f1 = (Object) "", f2 = (long) 1; long f3 = (long) 1, f4 = (int) 1; static final byte B1 = (byte) 1, B2 = (byte) 200; double f5 = (double) 1 / 3, f6 = (float) 1;
  int r13() { return (int) 'c' + (byte) 1; }
  @SuppressWarnings((String) "x") void ann() { }
}
