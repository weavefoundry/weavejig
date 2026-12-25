package com.example.smoke.lint.checkstyle;
public class UsageDistanceScopes {
  void a1() { int a = 1; foo(); if (q) { foo(); if (q) { foo(); foo(a); } } }
  void a2() { int a = 1; foo(); if (q) { foo(); if (a) { foo(); foo(a); } } }
  void a3() { int a = 1; foo(); if (q) { foo(); foo(a); foo(a); } }
  void a4() { int a = 1; foo(); if (q) foo(a); }
  void a5() { int a = 1; foo(); if (q) { foo(a); } }
  void a6() { int a = 1; foo(); if (q) { foo(); } else { foo(); foo(a); } }
  void a7() { int a = 1; foo(); if (q) { foo(); } else if (p) { foo(); foo(a); } }
  void a8() { int a = 1; foo(); if (q) { foo(); } else if (a) { foo(); foo(a); } }
  void a9() { int a = 1; foo(); if (q) { foo(); } else if (p) { foo(); } else { foo(); foo(a); } }
  void b1() { int a = 1; foo(); if (q) { foo(); } else if (p) { foo(a); } else { foo(); foo(a); } }
  void b2() { int a = 1; foo(); if (q) foo(); else foo(a); }
  void b3() { int a = 1; foo(); while (q) foo(a); }
  void b4() { int a = 1; foo(); while (q) if (p) foo(a); }
  void b5() { int a = 1; foo(); while (q) if (p) { foo(); foo(a); } }
  void b6() { int a = 1; foo(); for (int i = 0; i < a; i++) { foo(); } }
  void b7() { int a = 1; foo(); for (int i = 0; i < q; i += a) { foo(); } }
  void b8() { int a = 1; foo(); for (;;) foo(a); }
  void b9() { int a = 1; foo(); for (int i : q) foo(a); }
  void c1() { int a = 1; foo(); do foo(a); while (q); }
  void c2() { int a = 1; foo(); do { foo(); if (q) { foo(); foo(a); } } while (q); }
  void c3() { int a = 1; foo(); try { foo(); } catch (E e) { foo(); foo(a); } finally { foo(); } }
  void c4() { int a = 1; foo(); try { foo(); } catch (E e) { foo(); foo(a); } catch (F e) { foo(); foo(a); } }
  void c5() { int a = 1; foo(); try (X x = a) { foo(); } }
  void c6() { int a = 1; foo(); try (X x = q) { foo(); foo(a); } }
  void c7() { int a = 1; foo(); try (X x = a) { foo(); foo(a); } }
  void c8() { int a = 1; foo(); try { if (q) { foo(); foo(a); } } finally { } }
  void c9() { int a = 1; foo(); switch (q) { case 1: foo(); foo(a); break; case 2: foo(); } }
  void d1() { int a = 1; foo(); switch (q) { case 1: foo(); break; case 2: foo(); foo(a); } }
  void d2() { int a = 1; foo(); switch (q) { case 1: { foo(); foo(a); break; } case 2: foo(); } }
  void d3() { int a = 1; foo(); switch (q) { case 1 -> { foo(); foo(a); } default -> foo(); } }
  void d4() { int a = 1; foo(); switch (q) { case 1 -> foo(a); default -> foo(); } }
  void d5() { int a = 1; foo(); switch (q) { case 1 -> foo(a); default -> foo(a); } }
  void d6() { int a = 1; foo(); switch (q) { case 1: foo(); if (q) { foo(); foo(a); } break; } }
  void d7() { int a = 1; foo(); synchronized (a) { foo(); foo(a); } }
  void d8() { int a = 1; foo(); synchronized (q) { foo(); } }
  void d9() { int a = 1; foo(); { foo(); { foo(); foo(a); } } }
  void e1() { int a = 1; foo(); { foo(); foo(a); } foo(a); }
  void e2() { int a = 1; foo(); { foo(a); } }
  void e3() { int a = 1; foo(); x: { foo(); foo(a); } }
  void e4() { int a = 1; foo(); x: while (q) { foo(); foo(a); } }
  void e5() { int a = 1; foo(); class X { void f() { foo(); foo(a); } } }
  void e6() { int a = 1; if (q) { int b = a; } }
  void e7() { int a = 1; foo(); if (q) { int b = a; } }
  void e8() { int a = 1; if (q) { int b = 1; foo(b); int c = a; } }
  void e9() { int a = 1; if (q) { c.x(); c.w(a); } }
  void f1() { int a = 1; c.x(); if (q) { c.x(); c.w(a); } }
  void f2() { int a = 1; c.x(); c.y(); c.w(a); }
  void f3() { int a = 1; if (q) { c.x(); c.y(); c.w(a); } }
  void f4() { int a = 1; foo(); return () -> { foo(); foo(a); }; }
  void f5() { int a = 1; foo(); foo(new X() { void f() { foo(); foo(a); } }); }
  void f6() { int a = 1; foo(); if (q) { foo(); return a; } }
  void f7() { int a = 1; foo(); if (q) { foo(); throw a; } }
  void f8() { int a = 1; foo(); if (q) { foo(); class X { int c = a; } } }
  void f9() { int a; foo(); if (q) { foo(); a = 1; } else { foo(); a = 1; } foo(a); }
  void g1() { int a; foo(); if (q) { foo(); a = 1; } else { foo(); a = 1; } }
  void g2() { int a = 1; if (q) { foo(); } if (q) { foo(); foo(a); } }
  void g3() { int a = 1; { foo(); } if (q) { foo(); foo(a); } }
  void g4() { int a = 1; { foo(); } { foo(); foo(a); } }
  void g5() { int a = 1; synchronized (q) { foo(); } { foo(); foo(a); } }
  void g6() { int a = 1; foo(); if (q) ; else { foo(); foo(a); } }
  void g7() { int a = 1; foo(); for (int i = 0; i < 1; i++) { foo(); foo(a); } }
  void g8() { int a = 1; foo(); if (foo()) if (q) { foo(); foo(a); } }
  void g9() { int a = 1; foo(); if (q) { foo(); } else { if (q) { foo(); foo(a); } } }
}
