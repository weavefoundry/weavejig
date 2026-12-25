package com.example.smoke.lint.checkstyle;
public class UsageDistances {
  void a1() { int a = 1; foo(); foo(); foo(a); }
  void a2() { int a = 1; int b = 2; foo(); foo(a); foo(b); }
  void a3() { int a = 1; int b = 2; foo(b); foo(a); }
  void a4() { int a = 1; a = 2; foo(); foo(a); }
  void a5() { int a; foo(); a = 2; }
  void a6() { int a; foo(); foo(); }
  void a7() { int a = 1; b = 2; c = 3; foo(a); }
  void a8() { int a = 1; if (q) { foo(); } if (q) { foo(); } foo(a); }
  void a9() { int a = 1; foo(); if (q) { foo(); foo(a); } }
  void b1() { int a = 1; foo(); if (a) { foo(); foo(a); } }
  void b2() { int a = 1; foo(); if (q) { foo(); foo(a); } foo(a); }
  void b3() { int a = 1; foo(); if (q) { foo(); foo(a); } else { foo(); foo(); foo(a); } }
  void b4() { int a = 1; foo(); while (q) { foo(); foo(a); } }
  void b5() { int a = 1; foo(); while (a) { foo(); foo(a); } }
  void b6() { int a = 1; foo(); do { foo(); foo(a); } while (q); }
  void b7() { int a = 1; foo(); do { foo(); foo(); } while (a); }
  void b8() { int a = 1; foo(); for (;;) { foo(); foo(a); } }
  void b9() { int a = 1; foo(); for (int i = a;;) { foo(); foo(a); } }
  void c1() { int a = 1; foo(); for (x b : a) { foo(); foo(a); } }
  void c2() { int a = 1; foo(); for (x b : c) { foo(); foo(a); } }
  void c3() { int a = 1; foo(); try { foo(); foo(a); } finally { foo(); foo(a); } }
  void c4() { int a = 1; foo(); try { foo(); foo(); } finally { foo(); foo(a); } }
  void c5() { int a = 1; foo(); try { foo(); foo(); } catch (E e) { foo(); foo(a); } }
  void c6() { int a = 1; foo(); switch (q) { case 1: foo(); foo(a); break; case 2: foo(a); } }
  void c7() { int a = 1; foo(); switch (a) { case 1: foo(); foo(a); break; case 2: foo(a); } }
  void c8() { int a = 1; foo(); synchronized (q) { foo(); foo(a); } }
  void c9() { int a = 1; foo(); { foo(); foo(a); } }
  void d1() { int a = 1; foo(); Runnable r = () -> { foo(); foo(a); }; }
  void d2() { int a = 1; foo(); foo(() -> { foo(); foo(a); }); }
  void d3() { int a = 1; foo(); return a; }
  void d4() { final int a = 1; foo(); foo(); return a; }
  void d5() { int a = 1, b = 2; foo(); foo(); foo(a); foo(b); }
  void d6() { int a = 1; int b = a; int c = 2; foo(); foo(b); foo(c); }
  void d7() { int a = 1; int b = 1; int c = 2; int d = 3; foo(a); foo(b); foo(c); foo(d); }
  void d8() { int a = 1; int b = foo(); int c = foo(); foo(a); }
  void d9() { int a = 1; class X { } foo(); foo(a); }
  void e1() { int a = 1; foo(); foo(); this.a = 2; foo(a); }
  void e2() { int a = 1; foo(); foo(); a(); foo(); foo(a); }
  void e3() { int a = 1; foo(); foo(); x.a(); x.a = 1; foo(a); }
  void e4() { int a = 1; ; ; foo(a); }
  void e5() { int a = 1; assert q; throw a; }
  void e6() { int a = 1; int b; foo(); b = 2; foo(a); foo(b); }
  void e7() { int a = 1; foo(); foo(); a.b(); }
  void e8() { int a = 1; foo(); foo(); a.b.c(); }
  void e9() { A a = new A(); foo(); a.b(); foo(); }
  UsageDistances() { int a = 1; foo(); foo(); foo(a); }
  { int a = 1; foo(); foo(); foo(a); }
  static { int a = 1; foo(); foo(); foo(a); }
  Runnable r = () -> { int a = 1; foo(); foo(); foo(a); };
}
