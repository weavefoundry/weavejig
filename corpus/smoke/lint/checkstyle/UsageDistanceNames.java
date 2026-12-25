package com.example.smoke.lint.checkstyle;
public class UsageDistanceNames {
  void a1() { int a = 1; foo(); int b = a; }
  void a2() { int a = 1; foo(); foo(); int b = 1 + a; foo(a); }
  void a3() { int a = 1; int b = 1; int c = b; foo(a); }
  void a4() { int a = 1; int b = 1; b = 2; foo(b); foo(a); }
  void a5() { int a = 1; int b = 1; b.x(); foo(b); foo(a); }
  void a6() { int a = 1; int b; b = 2; foo(a); }
  void a7() { int a = 1; b.x(); foo(b); foo(a); }
  void a8() { int a = 1; int b = foo(); if (b) { foo(); } foo(a); }
  void a9() { int a = 1; int b = foo(); foo(); if (b) { foo(); } foo(a); }
  void b1() { int a = 1; foo(); { foo(a); } }
  void b2() { int a = 1; foo(); { foo(a); } foo(); foo(a); }
  void b3() { int a = 1; foo(); { foo(); } foo(); foo(a); }
  void b4() { int a = 1; foo(); synchronized (q) { foo(); } foo(); foo(a); }
  void b5() { int a = 1; foo(); synchronized (a) { foo(); } foo(); foo(a); }
  void b6() { int a = 1; foo(); foo(); x: while (q) { foo(a); } }
  void b7() { int a = 1; foo(); foo(); x: foo(); foo(a); }
  void b8() { int a = 1; foo(); int b; int c = 1; class X { int d = a; } foo(a); }
  void b9() { int a = 1; foo(); class X { int d; } class Y { } foo(a); }
  void c1() { int a = 1; foo(); if (q) { int z = 1; foo(); foo(); } foo(a); }
  void c2() { int a = 1; foo(); break; continue; foo(a); }
  void c3() { int a = 1; foo(); foo(); a++; }
  void c4() { int a = 1; foo(); foo(); a = a + 1; }
  void c5() { int a = 1; foo(); foo(); x[a] = 1; }
  void c6() { int a = 1; foo(); foo(); a[1] = 1; }
  void c7() { int a = 1; foo(); foo(); foo(a::foo); }
  void c8() { int a = 1; foo(); foo(); foo(new a()); }
  void c9() { int a = 1; foo(); foo(); foo((a) q); }
  void d1() { int a = 1; foo(); foo(); foo((a) -> q); }
  void d2() { int a = 1; foo(); foo(); foo(a -> q); foo(a); }
  void d3() { int a = 1; foo(); foo(); a: foo(); foo(a); }
  void d4() { int a = 1; foo(); foo(); { int a = 2; } foo(a); }
  void d5() { int a = 1; foo(); foo(); a b = 2; foo(a); }
  void d6() { int a = 1; foo(); foo(); foo(x.a, this.a, a(), x.a()); foo(a); }
  void d7() { int a = 1; foo(); foo(); foo(x.a.b, this.a.b); foo(a); }
  void d8() { int a = 1; foo(); foo(); foo(new X() { int a; }); foo(a); }
  void d9() { int a = 1; foo(); foo(); foo(new X() { void a() { } }); foo(a); }
  void e1() { int a = 1; foo(); foo(); foo(new X() { void f(int a) { } }); foo(a); }
  void e2() { int a = 1; foo(); foo(); switch (q) { case a: } foo(a); }
  void e3() { int a = 1; foo(); foo(); for (int a : q) { } foo(a); }
  void e4() { int a = 1; foo(); foo(); try (X a = q) { } foo(a); }
  void e5() { int a = 1; foo(); foo(); try (X b = a) { } foo(a); }
  void e6() { int a = 1; foo(); foo(); try { } catch (E a) { } foo(a); }
  void e7() { int a = 1; foo(); foo(); foo((X) a); }
  void e8() { int a = 1; foo(); foo(); foo((a.b) q); foo(a); }
  void e9() { int a = 1; foo(); foo(); foo(a.class); foo(a); }
  void f1() { int a = 1; foo(); foo(); a.this.foo(); foo(a); }
  void f2() { int a = 1; foo(); foo(); foo(X.super.a()); foo(a); }
  void f3() { int a = 1; foo(); foo(); foo(o instanceof a); foo(a); }
  void f4() { int a = 1; foo(); foo(); foo(o instanceof S a); foo(a); }
  void f5() { int a = 1; foo(); foo(); foo(new @A(a = 1) Q()); foo(a); }
  void f6() { int a = 1; foo(); foo(); }
  void f7() { int a = 1; foo(); foo(); assert a; }
  void f8() { int a = 1; foo(); foo(); foo(X.<a>f()); foo(a); }
  void f9() { int a = 1; foo(); foo(); foo(new a[1]); foo(a); }
  void g1() { int a = 1; foo(); foo(); foo(new int[a]); }
  void g2() { int a = 1; foo(); foo(); foo(a ? 1 : 2); }
  void g3() { int a = 1; foo(); foo(); foo(q[a]); }
  void g4() { int a = 1; foo(); foo(); foo(a[q]); }
  void g5() { int a = 1; foo(); foo(); foo(a.b[q].c); }
  void g6() { int a = 1; foo(); foo(); foo(a.b().c()); }
  void g7() { int a = 1; foo(); foo(); foo(q.b(a).c()); }
}
