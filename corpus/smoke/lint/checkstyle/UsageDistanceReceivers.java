package com.example.smoke.lint.checkstyle;
public class UsageDistanceReceivers {
  void a1() { int a = 1; c.x(); int b = a; }
  void a2() { int a = 1; c.x(); int b = d.w(a); }
  void a3() { int a = 1; c.x(); int b = c.w(a); }
  void a4() { int a = 1; c.x(); d.x(); int b = c.w(a); }
  void a5() { int a = 1; c.x(1).y(); c.x(2).y(); c.x(3).w(a); }
  void a6() { int a = 1; c.x().y(); c.x().y(); c.x().w(a); }
  void a7() { int a = 1; c[0].y(); c[1].y(); c[2].w(a); }
  void a8() { int a = 1; new C(1).y(); new D().y(); new C().w(a); }
  void a9() { int a = 1; new C(1).y(); new C(2).y(); new C(3).w(a); }
  void b1() { int a = 1; c.x(); c.y(); foo(a); }
  void b2() { int a = 1; c.x(); c.y(); c.w(a); foo(a); }
  void b3() { int a = 1; int b = foo(); foo(); int d = foo(b); c.w(a); }
  void b4() { int a = 1; c.x(); int b = c.y(); int d = 1; int e = a; }
  void b5() { int a = 1; c.x(); int b = c.y(); foo(); int e = a; }
  void b6() { int a = 1; c.x(); class X { int b = a; } }
  void b7() { int a = 1; c.x(); c.y(); class X { int b = a; } }
  void b8() { int a = 1; class X { int b = a; } }
  void b9() { int a = 1; c.x().y(); d.x().y(); d.x().w(a); }
  void c1() { int a = 1; "s".y(); "t".y(); "s".w(a); }
  void c2() { int a = 1; (c).y(); (d).y(); (c).w(a); }
  void c3() { int a = 1; (c).y(); (c).y(); (c).w(a); }
  void c4() { int a = 1; c.d().y(); c.d().y(); c.d().w(a); }
  void c5() { int a = 1; c().y(); d().y(); c().w(a); }
  void c6() { int a = 1; c(1).y(); c(2).y(); c(3).w(a); }
  void c7() { int a = 1; c.d[1].y(); c.d[2].y(); c.d[1].w(a); }
  void c8() { int a = 1; c.x().y(); }
  void c9() { int a = 1; c.x(a).y(); }
  void d1() { int a = 1; c.x().y(a); }
  void d2() { int a = 1; c.x(a).y().z(); }
  void d3() { int a = 1; c.x(); c.y(a).z(); }
  void d4() { int a = 1; X.c().y(); X.c().y(); X.c().w(a); }
  void d5() { int a = 1; X.c(1).d(2).y(); X.c(1).d(3).y(); X.c(5).d(2).w(a); }
  void d6() { int a = 1; X.this.y(); X.this.y(); X.this.w(a); }
  void d7() { int a = 1; X.super.y(); X.super.y(); X.super.w(a); }
  void d8() { int a = 1; c.x(); c.y().z().z(); c.w(a); }
  void d9() { int a = 1; c.d.x(); c.d.y().z(); c.d.w(a); }
  void e1() { int a = 1; c . x(); c.y(); c/**/.w(a); }
  void e2() { int a = 1; int b = foo(a); }
  void e3() { int a = 1; foo(); if (q) { int b = a; } }
  void e4() { int a = 1; a.x(); foo(); }
  void e5() { int a = 1; a.x++; }
  void e6() { int a = 1; c.x(); c.y(); c.w().w(a); }
  void e7() { int a = 1; c.y().z(); c.y().w(a); }
  void e8() { int a = 1; c.y(a).z(); c.y().w(); }
  void e9() { int a = 1; c.y(); c.d().y(a); }
}
