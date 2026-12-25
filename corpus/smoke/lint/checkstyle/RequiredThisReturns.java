package com.example.smoke.lint.checkstyle;
public class RequiredThisReturns {
  int f; final int g; final int h = 1; int u, w; private volatile int k; transient int l; protected int o; public int q;
  void a1(int g) { g = g + 1; }
  void a2(int h) { h = h + 1; }
  void a3(int u, int w) { u = u + 1; w = w + 1; }
  void a4(int k, int l, int o, int q) { k = k + 1; l = l + 1; o = o + 1; q = q + 1; }
  void s1(int a) { } static void s1(String a) { }
  static void s2(String a) { } void s2(int a) { }
  void s3(int a) { } static void s3(String a, int b) { }
  void s4(int... a) { } void s5(int a) { }
  void b1() { s1(1); s2(1); s3(1); s3(1, 2); s4(); s4(1); s4(1, 2); s5(); s5(1, 2); foo(g, h); }
  static void b2() { s1(1); s2(1); s3(1); s3(1, 2); s4(); }
  RequiredThisReturns() { g = 1; f = 1; int f = 1; f = f + 1; }
  void b3() { int f = 1; { f = f + 1; } }
  void b4() { int f = 1; foo(() -> { f = f + 1; }); }
  void b5() { int f = 1; if (q) { f = f + 1; } }
  void b6() { if (q) { int f = 1; f = f + 1; } }
  void b7() { while (q) { int f = 1; while (q) { f = f + 1; } } }
  int b8() { int f = 1; f = f + 1; return f; }
  int b9() { int f = 1; f = f + 1; return f + 1; }
  void c1() { int f = 1; f = f + 1; foo(f); this.f = f; }
  void c2() { int f = 1; f = f * 2; f -= 1; f *= 1; f /= 1; f %= 1; f <<= 1; f >>= 1; f >>>= 1; f &= 1; f |= 1; f ^= 1; }
  int c3() { { int f = 1; f = f + 1; } { int f = 1; return f; } }
  int c4() { { int f = 1; f = f + 1; } foo(() -> { return f; }); new X() { int y() { return f; } }; return 1; }
  int c5() { { int f = 1; f = f + 1; } new X() { int y() { return f; } }; return 1; }
  int c6() { { int f = 1; f = f + 1; return f; } }
  int c7() { try { int f = 1; f = f + 1; return f; } finally { } }
  int c8() { try { int f = 1; f = f + 1; } finally { return f; } }
  int c9() { switch (q) { case 1: int f = 1; f = f + 1; return f; case 2: f = f + 2; } }
  int d1() { switch (q) { case 1: int f = 1; f = f + 1; } }
  int d2() { switch (q) { case 1 -> { int f = 1; f = f + 1; } } }
  { int f = 1; f = f + 1; }
  static { int f = 1; f = f + 1; }
  static void d3() { int f = 1; f = f + 1; }
  Runnable r = () -> { int f = 1; f = f + 1; };
  void d4() { foo(() -> { int f = 1; f = f + 1; }); }
  void d5() { new X() { int f; void y() { int f = 1; f = f + 1; } }; }
  void d6() { new X() { void y() { int f = 1; f = f + 1; } }; }
  void d7() { synchronized (q) { int f = 1; f = f + 1; } }
  void d8() { for (int i : q) { int f = 1; f = f + 1; } }
  void d9() { for (;;) { int f = 1; f = f + 1; } }
  void e1() { do { int f = 1; f = f + 1; } while (q); }
  void e2() { int f = 1; f = f + 1; { int f = 2; f = f + 2; } }
  void e3() { int f = f; f = foo(f, x -> f); }
  void e4() { f = f + 1; int f = 1; f = 2; }
  void e5(int f) { int g = 1; g = g + 1; }
  void e6() { try { } catch (X e) { int f = 1; f = f + 1; } }
  void e7() { int f = 1; f = f + 1; this.g = 1; }
  void e8() { int f = 1; f = f + 1; foo(this.f()); }
  void e9() { int f = 1; foo(f = f + 1); }
}
