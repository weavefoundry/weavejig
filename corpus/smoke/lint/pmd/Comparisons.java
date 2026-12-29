package org.Example.comparisons;

import static java.lang.Double.NaN;

class Comparisons {
  static final double N = Double.NaN;
  boolean a(double d, float f, Double b, Object o) {
    boolean x = d == Double.NaN;
    x = Double.NaN == d;
    x = d != Double.NaN;
    x = f <= Float.NaN;
    x = f >= Float.NaN;
    x = f < Float.NaN;
    x = f > Float.NaN;
    x = d == NaN;
    x = d == N;
    x = d == java.lang.Double.NaN;
    x = d == (Double.NaN);
    x = (d) == -Double.NaN;
    x = b.equals(Double.NaN);
    x = d == Other.NaN;
    double y = d + Double.NaN;
    x = d == d + Double.NaN;
    x = Double.isNaN(d);
    x = d == Double.NaN && f == Float.NaN;
    x = d
        == Double.NaN;
    x = b == (Double) Double.NaN;
    return x;
  }
  boolean isFoo() { return false; }
  boolean q = (isFoo() == true);
  boolean q2 = isFoo() == false;
  boolean q3 = true == isFoo();
  boolean q4 = isFoo() != true;
  boolean q5 = !true;
  boolean q6 = isFoo() || true;
  boolean q7 = isFoo() && false;
  boolean q8 = isFoo() ? true : false;
  boolean q9 = isFoo() == (true);
  boolean q10 = isFoo() == Boolean.TRUE;
  boolean q11 = isFoo() == true || isFoo() == false;
  boolean q12 = !(isFoo() == true);
  boolean q13 = !!isFoo();
  boolean q14 = !(!isFoo());
  boolean q15 = true == false;
  boolean q16 = isFoo() ? true : isFoo();
  boolean q17 = isFoo() == !true;
  boolean q18(Object o) { return o == (Object) true; }
  boolean q19(Object o) { return o.equals(true); }
  boolean q20 = isFoo() ^ true;
  boolean q21 = isFoo() | true;
  long l1 = 432l;
  long l2 = 0x1fl;
  long l3 = 432L;
  long l4 = -1l;
  long l5 = 1_0l;
  long l6 = 0b1l;
  long l7 = 07l;
  void sw(int a) {
    switch (a) {
      case 1:
      mylabel:
        break;
      case 2:
        foo: for (;;) { break foo; }
      case 3: {
        bar: a++;
      }
      default:
        other:
        while (true) { inner: a++; }
    }
    switch (a) {
      case 1 -> { lab: a++; }
      default -> { }
    }
    int v = switch (a) {
      case 1: l: a++; yield 1;
      case 2: yield new Object() { int f() { m: return 1; } }.f();
      default: yield 2;
    };
    out: switch (a) { default: break out; }
    if (a > 1) { switch (a) { case 3: if (a > 2) { deep: a++; } } }
    switch (a) { case 1: Runnable r = () -> { k: sw(1); }; }
  }
}
