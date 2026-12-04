package com.example.smoke.lint.checks;

import java.util.function.*;

public class Parens {
  int f; boolean bf; String s; int[] arr; Object o;
  int m(int a, int b, boolean c, boolean d) {
    int x = (a);
    x = (a + b);
    x = (1);
    x = ("s").length();
    x = (a) + b;
    x = (a + b) * 2;
    x = a + (b * 2);
    x = (a * b) + 2;
    x = a - (b - 1);
    x = a - (b + 1);
    x = (a + b) + 1;
    x = a + (b + 1);
    x = -(a);
    x = -(a + b);
    x = (-a);
    x = (a++);
    x = (int) (a + b);
    x = (int) (a);
    x = ((a + b));
    x = ((a));
    x = (f);
    x = (this.f);
    x = (arr[0]);
    x = (m(1, 2, c, d));
    x = (s.length());
    x = (new Parens()).f;
    x = (new Parens().f);
    x = (c ? a : b);
    x = c ? (a) : (b);
    x = (c) ? a : b;
    x = (c && d) ? a : b;
    x = c ? (a + b) : (a - b);
    x += (a + b);
    x += (a);
    boolean y = (c);
    y = (c && d);
    y = (c) && d;
    y = (c && d) || c;
    y = c || (c && d);
    y = (c || d) && c;
    y = (a > b) && c;
    y = (a == b) || (a != b);
    y = !(c);
    y = !(c && d);
    y = (!c);
    y = (a > b);
    y = (a) > b;
    y = (a + 1) > b;
    y = (o instanceof String);
    y = (o instanceof String) && c;
    y = !(o instanceof String);
    y = (o) instanceof String;
    y = (c == d) == c;
    y = (a & b) == 0;
    y = (a | b) > (a ^ b);
    x = (a & b);
    x = (a << 2) + 1;
    x = a | (b & 1);
    if ((c)) {}
    if ((c && d)) {}
    if (c && (d)) {}
    if ((a > b)) {}
    while ((c)) {}
    do {} while ((c));
    for (int i = (0); (i < a); i += (1)) {}
    switch ((a)) { default: }
    synchronized ((this)) {}
    m((a), (a + b), (c), (d && c));
    assert (c);
    assert (c) : ("m");
    String t = (s) + ("x") + (1) + (null) + (true);
    t = ("a" + "b");
    t = (String) (o);
    arr[(a)] = (b);
    Object q = (Object) (s);
    Runnable r = (() -> {});
    Function<Integer, Integer> fn = (v) -> v;
    Function<Integer, Integer> fn2 = (Integer v) -> v;
    BiFunction<Integer, Integer, Integer> fn3 = (v, w) -> (v + w);
    Supplier<Integer> sup = () -> (1);
    Supplier<Integer> sup2 = () -> { return (1); };
    Function<Integer, Integer> fn4 = v -> (v);
    int[] ar2 = { (a), (a + b) };
    throw new IllegalStateException(("x"));
  }
  int r1(int a) { return (a); }
  int r2(int a) { return (a + 1); }
  boolean r3(int a) { return (a > 1); }
  boolean r4(boolean a) { return (!a); }
  int r5(int a) { return ((a)); }
  int r6(int a) { return (a) + 1; }
  Object r7() { return (null); }
  String r8() { return ("s"); }
  int field1 = (1);
  int field2 = (1 + 2);
  @SuppressWarnings(("x")) int ann;
  enum E { A((1)), B(1 + (2)); E(int v) {} }
}
