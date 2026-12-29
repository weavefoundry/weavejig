package com.example.smoke.lint.checkstyle;
public class UsageDistanceRuns {
  void a1() { int a = 1; c.x(); c.w(a); }
  void a2() { int a = 1; foo(); c.x(); c.w(a); }
  void a3() { int a = 1; c.x(); foo(); c.w(a); }
  void a4() { int a = 1; c.x(); d.y(); c.w(a); }
  void a5() { int a = 1; d.y(); c.w(a); }
  void a6() { int a = 1; c.w(a); }
  void a7() { int a = 1; c.x(); c.w(a); foo(); foo(a); }
  void a8() { int a = 1; c.x(); int b = 1; c.w(a); }
  void a9() { int a = 1; c.x(); int b; c.w(a); }
  void b1() { int a = 1; c.x(); int b = c.y(); c.w(a); }
  void b2() { int a = 1; c.x(); b = c.y(); c.w(a); }
  void b3() { int a = 1; this.c.x(); this.d.y(); this.c.w(a); }
  void b4() { int a = 1; this.x(); this.y(); this.w(a); }
  void b5() { int a = 1; this.c.x(); c.y(); c.w(a); }
  void b6() { int a = 1; c.d.x(); c.d.y(); c.d.w(a); }
  void b7() { int a = 1; c.d.x(); c.e.y(); c.f.w(a); }
  void b8() { int a = 1; e.d.x(); f.d.y(); g.d.w(a); }
  void b9() { int a = 1; super.x(); super.y(); super.w(a); }
  void c1() { int a = 1; c.x(); if (q) { } c.w(a); }
  void c2() { int a = 1; if (q) { } c.x(); c.w(a); }
  void c3() { int a = 1; c.x(); c.y(); c.w(q, z.f(a)); }
  void c4() { int a = 1; c.x(); c.y(); c.w().f(a); }
  void c5() { int a = 1; c.x(); c.y(); c.w(a).f(); }
  void c6() { int a = 1; c().x(); c().y(); c().w(a); }
  void c7() { int a = 1; c[0].x(); c[0].y(); c[0].w(a); }
  void c8() { int a = 1; c.x(); c.y(); c.w(() -> { foo(a); }); }
  void c9() { int a = 1; c.x(); c.y(); a.w(); }
  void d1() { int a = 1; a.x(); a.w(); }
  void d2() { int a = 1; c.<A>x(); c.<A>w(a); }
  void d3() { int a = 1; new C().x(); new C().w(a); }
  void d4() { int a = 1; c.x(); c.y(); return; }
  void d5() { int a = 1; c.x(); c.y(); c = a; }
  void d6() { int a = 1; c.x(); c.y(); c.w = a; }
  void d7() { int a = 1; c.x(); c.y(); int b = c.w(a); }
  void d8() { int a = 1; c.x(); c.y(); if (c.w(a)) { } }
  void d9() { int a = 1; ; c.x(); ; c.y(); c.w(a); }
  void e1() { int a = 1; C c = new C(); int b = 2; c.x(b); int d = 3; c.w(a); c.w(d); }
  void e2() { int a = 1; class C { } c.x(); c.w(a); }
  void e3() { int a = 1; { c.x(); } c.x(); c.w(a); }
  void e4() { int a; c.x(); c.w(a); }
  void e5() { int a = c.y(); c.x(); c.w(a); }
  void e6() { X a = new X(); c.x(); c.w(a); }
  void e7() { X a = d.a(); c.x(); c.w(a); }
  void e8() { int a = 1; c.x(); (c).w(a); }
  void e9() { int a = 1; c.x(); ((X) c).w(a); }
  void f1() { int a = 1; c.x(); c.y().z(); c.w(a); }
  void f2() { int a = 1; X.x(); c.X.y(); X.w(a); }
  void f3() { int a = 1; p.X.x(); X.y(); X.w(a); }
  void f4() { int a = 1; p.X.x(); p.X.y(); X.w(a); }
  void f5() { int a = 1; c.x(); c.y(); this.c.w(a); }
  void g1() { int a = 1; foo(a); }
  void g2() { int a = 1; foo(a); }
  void g3() { int a = 1; foo(a); }
  void g4() { int a = 1; foo(); }
  int g5() { return switch (q) { case 1: int a = 1; foo(); foo(); default: }; }
}
