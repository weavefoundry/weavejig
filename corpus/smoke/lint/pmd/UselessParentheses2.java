package pmd;

import java.util.function.*;
class UselessParentheses2 {
  Object o; int a; int i; boolean b; long l;
  int m1() { return (-a); }
  boolean m2() { return (!b); }
  int m3() { return (a++); }
  int m4() { return ((int) l); }
  void m5() {
    int x = (-a);
    boolean y = (!b);
    x = (-a);
    y = (!b);
    x = (a++);
    x = ((int) l);
    x = -(-a);
    x = -(+a);
    x = -(a++);
    x = -(++a);
    y = !(!b);
    y = !((Boolean) o);
    x = (int) ((long) a);
    x = (int) (-a);
    y = (boolean) (!b);
    x = (int) (a++);
    f(-(a));
    f((-a));
    f(((int) l));
    Runnable r = (() -> {});
    Supplier<Integer> s = (() -> 1);
    r = (() -> {});
    f2((() -> {}));
    Object c = (Runnable) (() -> {});
    s = b ? (() -> 1) : null;
  }
  Runnable m6() { return (() -> {}); }
  void f(int v) {}
  void f2(Runnable r) {}
}
