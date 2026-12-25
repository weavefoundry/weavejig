package com.example.smoke.lint.checkstyle;
public class RequiredThisScopes {
  int f; static int sf; final int ff = 1; String s;
  void a1(int f) { f = f + 1; return; }
  int a2(int f) { f = f + 1; return f; }
  int a3(int f) { f = f + 1; return 1; }
  int a4(int f) { f = f + 1; return f + 1; }
  int a5(int f) { f = f + 1; return (f); }
  int a6(int f) { f = f + 1; if (q) { return f; } return 1; }
  int a7(int f) { return f; f = f + 1; }
  void a8(int f) { f = f + 1; this.f = f; }
  void a9(int f) { this.f = f; f = f + 1; }
  void b1(int f) { f = f + 1; foo(f); }
  void b2(int f) { f = this.f; }
  void b3(int f) { f = this.f + f; }
  void b4(int f) { f = x.f; }
  void b5(int f) { f = f(); }
  void b6(int f) { f = foo(f); foo(f); }
  void b7() { int f = 1; f = f + 1; }
  void b8() { int f = 1; f += 1; }
  void b9() { int f; f = f + 1; foo(f); }
  void c1() { for (int f = 1;;) { f = f + 1; } }
  void c2() { for (int f : q) { f = f + 1; } }
  void c3() { try { } catch (E f) { f = f + 1; } }
  void c4() { try (X f = q) { f = f + 1; } }
  void c5() { foo((int f) -> { f = f + 1; }); }
  void c6() { foo((f) -> { f = f + 1; }); }
  void c7() { foo(f -> { f = f + 1; }); }
  void c8(int f) { if (q) { f = f + 1; } }
  void c9(int f) { while (q) { f = f + 1; } }
  void d1(int f) { foo(() -> { f = f + 1; }); }
  void d2(int f) { new X() { void g() { f = f + 1; } }; }
  void d3(int f) { int g = f = f + 1; }
  void d4(int f) { foo(f = f + 1); }
  void d5(int f) { if ((f = f + 1) > 1) { } }
  void d6(int f) { f -= 1; f *= 1; f /= 1; f %= 1; f <<= 1; f >>= 1; f >>>= 1; f &= 1; f |= 1; f ^= 1; }
  void d7(int f) { f[0] = f; }
  void d8(int f) { f.x = f; }
  void d9(int f) { (f) = f; }
  void e1(int f) { f = f == null ? 1 : f; }
  void e2(String s) { s = s.trim(); }
  String e3(String s) { s = s.trim(); return s; }
  String e4(String s) { s = s.trim(); return s.trim(); }
  static void e5(int f) { f = f + 1; }
  static void e6(int sf) { sf = sf + 1; }
  void e7(int sf) { sf = sf + 1; }
  void e8(int ff) { ff = ff + 1; }
  RequiredThisScopes(int f) { f = f + 1; }
  RequiredThisScopes(int f, int x) { f = x + f; }
  RequiredThisScopes(int f, long x) { this.f = f; f = f + 1; }
  RequiredThisScopes(int f, byte x) { f = f + 1; this.f = f; }
  void e9(int f, int g) { f = f + 1; f = f + 2; }
  void f1(final int f) { f = f + 1; }
  void f2(int f) { f = f + 1; { this.f = 2; } }
  void f3(int f) { f = f + 1; this.f += 2; }
  void f4(int f) { f = f + 1; this.f++; }
  void f5(int f) { f = f + 1; foo(this.f); }
  void f6(int f) { f = f + 1; this.s = f; }
  void f7(int f) { f = f + 1; x.f = f; }
  void f8(int f) { f += 1; return; }
  int f9(int f) { f += 1; return f; }
  int g1(int f) { f += 1; return f * 2; }
  int g2(int f) { f += 1; return foo(f); }
  int g3(int f) { f += 1; return foo(() -> { return f; }); }
  int g4(int f) { f += 1; foo(() -> { return f; }); }
  class I { void a(int f) { f = f + 1; } }
  class J { int f; void a(int f) { f = f + 1; } }
  Runnable r = (f) -> { f = f + 1; };
  record R(int a) { R { a = a + 1; } R(int a, int b) { a = a + 1; } void t(int a) { a = a + 1; } }
  enum E { A; int k; void t(int k) { k = k + 1; } }
  interface IF { int k = 1; default void t(int k) { k = k + 1; } }
  void g5(int... f) { f = f + 1; }
  void g6(int f) { ; f = f + 1; ; }
  void g7(int f) { class X { int f; void m(int f) { f = f + 1; } } }
  void g8(int f) { f = f + 1; int f = 2; }
  void g9(int f) { f = foo(() -> f); }
  void h1(int f) { f = new X() { int f; }; }
  void h2(int f) { f = new f(); }
  void h3(int f) { f = (f) g; }
  void h4(int f) { f = f.x; }
  void h5(int f) { f = g[f]; }
  void h6(int f) { f = f::x; }
  void h7(int f) { f = x.y(f).z; }
}
