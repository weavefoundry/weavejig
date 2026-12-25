package com.example.smoke.lint.checkstyle;
import static x.Y.stat;
public class RequiredThis {
  int f; static int sf; final int ff = 1;
  void m() {} static void sm() {}
  void a1() { f = 1; }
  void a2(int f) { f = 1; }
  void a3(int f) { this.f = f; }
  void a4(int f) { foo(f); }
  void a5() { int f = 1; foo(f); }
  void a6() { int f = this.f; }
  void a7() { int f = f + 1; }
  void a8() { f = 2; int f = 1; }
  void a9() { if (q) { int f = 1; } f = 1; }
  void b1() { m(); this.m(); sm(); }
  void b2(int f) { f += 1; }
  void b3(int f) { f++; }
  void b4(int f) { f = 1; foo(f); }
  void b5(int f) { return f; }
  int b6(int f) { f = 1; return f; }
  int b7(int f) { if (q) { f = 1; } return f; }
  void b8(int sf) { sf = 1; }
  void b9(int f) { f = f + 1; }
  void c1(int f) { f = f; }
  void c2(int f) { f = foo(f); }
  void c3(int f) { x = f; }
  void c4(int f) { for (;;) { f = 1; } }
  void c5(int f) { Runnable r = () -> { f = 1; }; }
  void c6(int f) { new Object() { void g() { f = 1; } }; }
  void c7() { new Object() { void g() { f = 1; m(); } }; }
  void c8() { Runnable r = () -> { f = 1; m(); }; }
  void c9() { for (int f = 0; f < 1; f++) { f = 1; } }
  void d1() { for (int f : q) { f = 1; } }
  void d2() { try { } catch (E f) { f = 1; } f = 1; }
  void d3() { try (X f = q) { f = 1; } f = 1; }
  void d4() { foo(f -> f = 1); }
  void d5() { foo((int f) -> { f = 1; }); f = 1; }
  void d6() { x.f = 1; x.m(); f.x = 1; f.m(); }
  void d7() { foo(f, m()); foo(this::m); foo(RequiredThis::m); }
  void d8() { int[] f = {1}; f[0] = 1; }
  void d9(int f) { f.x = 1; }
  static void e1() { f = 1; sf = 1; m(); }
  RequiredThis() { f = 1; m(); }
  RequiredThis(int f) { f = f; }
  RequiredThis(int f, int x) { f = x; }
  RequiredThis(int f, long x) { this.f = f; f = 1; }
  { f = 1; m(); }
  static { sf = 1; sm(); }
  int g = f; int h = m(); static int i = sf;
  class I { int z; void a() { f = 1; z = 1; m(); n(); } void n() { } }
  static class S { int z; void a() { f = 1; z = 1; m(); n(); } void n() { } }
  interface IF { int C = 1; default void d() { foo(C); e(); } void e(); }
  enum E { A(1), B; int k; E(int k) { k = 1; } void f() { foo(k); foo(A); } }
  record R(int a, int b) { R { a = 1; } int s() { return a + b(); } void t(int a) { a = 1; } }
  void e2(int f) { f = 1; f = 2; }
  void e3(int f) { this.f = 1; }
  void e4(int f) { { f = 1; } }
  void e5(int f) { switch (q) { case 1: f = 1; } }
  void e6(int f) { String.f = 1; }
  void e7() { undefined(); undefinedF = 1; stat(); }
  void e8(int f) { f = 1; this.f = f; }
  void e9(int f) { if (f == 1) { f = 2; } this.f = f; }
  void g1(int f) { f = 1; throw f; }
  void g2() { int f; f = 1; }
  void g3() { int f; f = 1; return f; }
  void g4() { int f = 1; f = 1; foo(f); }
}
