package com.example.smoke.lint.checkstyle;
public class UsageDistanceDeclarations {
  void a1() { int a = 1; int b = a; }
  void a2() { int a = 1; int c = 1; int b = a; }
  void a3() { int a = 1; int c = 1; int b = a; foo(a); }
  void a4() { int a = 1; int c = 1; c = 2; int b = a; foo(a); }
  void a5() { int a = 1; int b = a; foo(); foo(); foo(a); }
  void a6() { int a = 1; int c = foo(a); }
  void a7() { int a = 1; a b = 1; foo(); foo(a); }
  void a8() { int a = 1; foo(a); }
  void a9() { int a = 1; if (a) { } }
  void b1() { int a = 1; if (q) { a = 1; } }
  void b2() { int a; if (q) { a = 1; } }
  void b3() { int a; foo(); if (q) { a = 1; } }
  void b4() { int a = 1; class X { int y = a; } }
  void b5() { int a = 1; foo(() -> a); }
  void b6() { int a = 1; assert a; }
  void b7() { int a = 1; return a; }
  void b8() { int a = 1; throw a; }
  void b9() { int a = 1; foo(); }
  void c1() { int a = 1; foo(); foo(); foo(a); }
  void c2() { switch (q) { case 1: int a = 1; foo(); foo(a); break; case 2: foo(a); } }
  void c3() { switch (q) { case 1: int a = 1; foo(); case 2: foo(a); } }
  void c4() { switch (q) { case 1 -> { int a = 1; foo(); foo(a); } } }
  void c5() { switch (q) { case 1: { int a = 1; foo(); foo(a); } } }
  void c6() { for (int a = 1; q; foo(a)) { foo(); } }
  void c7() { if (q) { int a = 1; foo(); foo(a); } }
  void c8() { try (X a = q) { foo(); foo(a); } }
  void c9() { foo(new X() { int a = 1; void f() { foo(a); } { int a = 1; foo(); foo(a); } }); }
  void d1() { int a = 1; foo(); class X { void f() { int a = 1; foo(); foo(a); } } }
  void d2() { int a = 1; int b = 1; int c = a; int d = b; }
  void d3() { int a = 1; int b = 1; foo(); int c = a; int d = b; }
  void d4() { int a = 1; int b = 1; foo(); int c = 1; int d = b; }
  void d5() { int a = 1; int b = 1; int c = 1; c.x(); c.y(); c.z(); foo(a); }
  void d6() { int a = 1; c.x(); c.y(); c.z(); foo(a); }
  void d7() { X c = new X(); int a = 1; c.x(); c.y(); c.z(); foo(a); }
  void d8() { X c = new X(); int a = 1; c.x(); c.y(); c.z(); c.w(a); }
  void d9() { X c = new X(); int a = 1; c.x(); c.y(); foo(); c.w(a); }
  void e1() { X c = new X(); int a = 1; c.x(); c.y(); foo(c); foo(c, a); }
  void e2() { X c = new X(); int a = 1; c.x(); c.y(); c.x = 1; foo(c, a); }
  void e3() { X c = new X(); int a = 1; c.x(); c.y(); if (c.z()) { } foo(c, a); }
  void e4() { int a = 1; X c = new X(); c.x(); c.y(); c.z(); foo(c, a); }
  void e5() { int a = 1; X c = new X(); c.x(); c.y(); c.z(); c.w(a); }
  void e6() { X c = new X(); int a = 1; int b = 1; c.x(b); c.y(b); c.z(b); c.w(a); }
  void e7(int a) { int b = 1; foo(); foo(b); }
  int f = 1;
  void e8() { X c = new X(); int a = 1; c.x().y(); c.y().z(); c.w(a); }
  void e9() { X c = new X(); int a = 1; this.c.x(); this.c.y(); this.c.w(a); }
  void f1() { X c = new X(); int a = 1; x(); y(); w(a); }
  void f2() { X c = new X(); int a = 1; X.x(); X.y(); X.w(a); }
}
