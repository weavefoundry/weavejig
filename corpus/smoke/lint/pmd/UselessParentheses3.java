package pmd;

import java.util.function.*;
class UselessParentheses3 {
  int a; int i; boolean b; int[] arr; Integer boxed;
  void m() {
    int x = arr[(-i)];
    x = arr[(i++)];
    x += (-a);
    x = b ? (-a) : a;
    IntUnaryOperator f = v -> (-v);
    Supplier<Runnable> g = () -> (() -> {});
    switch ((-a)) { default: }
    if ((-a) > 0) {}
    Object p = (Object) (!b);
    long q = (long) (~a);
    x = (int) (+a);
    int[] ys = {(-a), (a++)};
    assert (!b);
    throw (new RuntimeException());
  }
  int n() { return (int) (-a); }
  void s() { synchronized ((this)) {} }
  void t() { Runnable r = b ? (() -> {}) : null; }
}
