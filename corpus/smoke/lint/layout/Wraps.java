package layout;

import java.util.*;
import java.util.function.*;

class Wraps<T extends Comparable<T> &
    Runnable, U extends Comparable<U>
    & Runnable> {
  int a = 1 +
      2;
  int b = 1
      + 2;
  int c =
      1 + 2;
  int d
      = 1 + 2;
  String s = "a" +
      "b" + // comment
      "c" + /* c */
      "d"
      + "e";
  void ops(int x, int y, Object o, boolean p, boolean q) {
    x = x -
        y;
    x = x *
        y;
    x = x /
        y;
    x = x %
        y;
    x = x <<
        y;
    x = x >>
        y;
    x = x >>>
        y;
    x = x &
        y;
    x = x |
        y;
    x = x ^
        y;
    p = x ==
        y;
    p = x !=
        y;
    p = x <
        y;
    p = x >
        y;
    p = x <=
        y;
    p = x >=
        y;
    p = p &&
        q;
    p = p ||
        q;
    p = o instanceof
        String;
    p = o
        instanceof String;
    x = p ?
        x :
        y;
    x = p
        ? x
        : y;
    x +=
        y;
    x
        += y;
    x -=
        y;
    x *=
        y;
    x /=
        y;
    x %=
        y;
    x <<=
        y;
    x >>=
        y;
    x >>>=
        y;
    x &=
        y;
    x |=
        y;
    x ^=
        y;
    x
        -= y;
    x
        *= y;
    x
        = y;
    x = -
        y;
    x = +
        y;
    x = ~
        y;
    p = !
        q;
    x++
        ;
    for (int i :
        new int[0]) { }
    for (int i
        : new int[0]) { }
    label:
    for (;;) { break label; }
    switch (x) {
      case 1:
        break;
      case 2
          : break;
      default:
    }
    assert p :
        "m";
    assert p
        : "m";
    Function<Integer, Integer> f = v ->
        v;
    Function<Integer, Integer> g = v
        -> v;
    Supplier<List<String>> h = ArrayList::
        new;
    Supplier<List<String>> k = ArrayList
        ::new;
    List<? extends
        Number> w;
    Map<String,
        ? super Integer> w2;
    x = x + // c
        y;
    x = x + /* c */
        y;
    x = x /* c */ +
        y;
    x = x
        /* c */ + y;
    x = x
        + /* c */ y;
    x = x +

        y;
    x = x + y; x = x +
        y;
    int[] arr = {1 +
        2, 3
        + 4};
    x = (x) +
        y;
    x = x + (
        y);
    String t = "a"
        + "b" +
        "c";
    Object cast = (Comparable<String> &
        Runnable) o;
    Object cast2 = (Comparable<String>
        & Runnable) o;
    try { } catch (IllegalStateException |
        IllegalArgumentException e) { }
    try { } catch (IllegalStateException
        | IllegalArgumentException e) { }
    x = x
        +y;
    x = x+
        y;
    x = x
        - -y;
    p = x <
        y && x >
        y;
  }
  <V extends Comparable<V> &
      Runnable> void generic() { }
  <V extends Comparable<V>
      & Runnable> void generic2() { }
  @SuppressWarnings(value =
      "x")
  void ann() { }
  @SuppressWarnings(value
      = "x")
  void ann2() { }
  int dflt(int v) { return v > 0 ?
      1 : 2; }
  enum E { A(1 +
      2); E(int v) { } }
  void separators(List<String> l, int x, int y) {
    l.stream()
        .map(s -> s)
        .count();
    l.stream().
        map(s -> s).
        count();
    foo(x,
        y);
    foo(x
        , y);
    int a,
        b;
    int c
        , d;
    int[] arr = {1,
        2};
    int[] arr2 = {1
        , 2};
    for (int i = 0,
        j = 0; i < 1; i++,
        j++) { }
    for (int i = 0;
        i < 1;
        i++) { }
    for (int i = 0
        ; i < 1
        ; i++) { }
    x = x
        ;
    java.util.
        List<String> q;
    java.util
        .List<String> q2;
    Function<Integer, Integer> f = Function.
        <Integer>identity();
    Function<Integer, Integer> g = Function
        .<Integer>identity();
    Supplier<List<String>> h = ArrayList::
        new;
    Supplier<List<String>> k = ArrayList
        ::new;
    int[] dims = new int
        [3];
    int[] dims2 = new int[
        3];
    int e = dims[
        0];
    int e2 = dims
        [0];
    foo(
        x, y
    );
    foo(x, y
    );
    foo
        (x, y);
    Map<String,
        String> m;
    Map<String
        , String> m2;
    this.
        foo(x, y);
    this
        .foo(x, y);
    varargs(1, 2
        , 3);
    Object o = int
        .class;
    Object o2 = int.
        class;
  }
  void foo(int x, int y) { }
  void varargs(int...
      v) { }
  void varargs2(int
      ... v) { }
  @SuppressWarnings({"a",
      "b"})
  void ann3() { }
  @SuppressWarnings({"a"
      , "b"})
  void ann4() { }
  @java.lang.
      Deprecated
  void ann5() { }
  @java.lang
      .Deprecated
  void ann6() { }
  @
      Deprecated
  void ann7() { }
  enum S { A,
    B
    , C }
  void thrower() throws IllegalStateException,
      IllegalArgumentException { }
  void thrower2() throws IllegalStateException
      , IllegalArgumentException { }
  class Impl implements Runnable,
      Comparable<Impl> { public void run() { } public int compareTo(Impl o) { return 0; } }
  class Impl2 implements Runnable
      , Comparable<Impl2> { public void run() { } public int compareTo(Impl2 o) { return 0; } }
  record R(int a,
      int b) { }
  record R2(int a
      , int b) { }
}
