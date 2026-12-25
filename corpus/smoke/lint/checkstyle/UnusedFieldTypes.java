package com.example.smoke.lint.checkstyle;
public class UnusedFieldTypes {
  static class A1 { private int a; } void m1(Object x) { x.a = 1; }
  static class A2 { private int b; } void m2(A2 x) { x.b = 1; }
  static class A3 { private int c; } void m3() { x.c(); }
  static class A4 { private int d; } void m4() { new A4().d = 1; }
  static class A5 { private int e; } void m5() { foo().e = 1; }
  static class A6 { private int f; } void m6() { this.f = 1; }
  static class A7 { private int g; } void m7() { A7.g = 1; }
  static class A8 { private int h; } void m8() { ((A8) x).h = 1; }
  static class A9 { private int i; } void m9() { x.y.i = 1; }
  static class B1 { private int j; } A1 fj; void n1() { fj.j = 1; }
  static class B2 { private int k; } B2 fk; void n2() { fk.k = 1; }
  static class B3 { private int l; } void n3() { B3 v = q; v.l = 1; }
  static class B4 { private int m; } void n4() { var v = q; v.m = 1; }
  static class B5 { private int n; } static class B6 { private int n; void o() { this.n = 1; } }
  static class B7 { private int o; } static class B8 { private int o; void o() { x.o = 1; } }
  static class B9 { private int p; } static class C1 { private int p; void o(B9 x) { x.p = 1; } }
  static class C2 { private int q; } static class C3 { private int q; } void n9(C3 x) { x.q = 1; }
  static class C4 { private int r; } static class C5 { private int r; } void o1() { x.r = 1; }
  static class C6 { private int s; } static class C7 { private int s; } void o2() { s = 1; }
  static class C8 { private int t; } static class C9 { private int t; } void o3() { foo(x::t); }
  static class D1 { private int u; } static class D2 { private int u; } void o4() { x.u(); }
  static class D3 { private int v; } static class D4 { private int v; } void o5() { new D3().v = 1; }
  private int w; static class D5 { private int w; } void o6(D5 x) { x.w = 1; }
  private int y; static class D6 { private int y; void o7(UnusedFieldTypes x) { x.y = 1; } }
  private int z; static class D7 { void o8() { x.z = 1; } }
  private int a1; class D8 { int a1; void o8() { this.a1 = 1; } }
  private int a2; class D9 { int a2; void o8() { UnusedFieldTypes.this.a2 = 1; } }
  private int a3; class E1 { void o8() { this.a3 = 1; } }
  private int a4; void p1() { this.x.a4 = 1; }
  private int a5; void p2() { super.a5 = 1; }
  private int a6; void p3() { (x).a6 = 1; }
  private int a7; void p4() { x[1].a7 = 1; }
  private int a8; void p5() { x.y().a8 = 1; }
  private int a9; void p6(UnusedFieldTypes x) { x.a9 = 1; }
  private int b1; void p7(String x) { x.b1 = 1; }
  private int b2; void p8() { String x; x.b2 = 1; }
  private int b3; String fx; void p9() { fx.b3 = 1; }
}
class U2b { void f() { x.c4 = 1; } }
class U2c { private int c4; private int c5; void m() { } }
class U2d { void f() { x.c5(); U2c c; c.c5 = 1; } }
