class UsageDistances { int f;
  void a() { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void b() { int x; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); x = 1; System.out.println(x); }
  void c() { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); x = 1; }
  void d() { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); }
  void e() { final int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e2() { long x = System.currentTimeMillis(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e3() { long x = System.nanoTime(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e4() { java.time.Instant x = java.time.Instant.now(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e5() { java.time.LocalDate x = java.time.LocalDate.now(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e6() { long x = 1 + System.nanoTime(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e7() { StopWatch x = StopWatch.createStarted(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void e8() { java.util.Date x = new java.util.Date(); a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); }
  void f() { int x = 0; int y = 1; int z = 2; int w = 3; int v = 4; System.out.println(x); }
  void f2() { int x = 0; int y = 1; a(); int z = 2; int w = 3; int v = 4; System.out.println(x); }
  void f3() { int x = 0; a(); int y = 1; a(); int z = 2; a(); int w = 3; int v = 4; System.out.println(x); }
  void f4() { int x = 0, y = 1; a(); a(); a(); System.out.println(x); a(); a(); System.out.println(y); }
  void g() { int x = 0; if (f == 1) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); } System.out.println(x); }
  void g2() { int x = 0; if (f == 1) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); } }
  void g3() { int x = 0; a(); b(); if (f == 1) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); } }
  void g4() { int x = 0; a(); b(); c(); a(); b(); c(); a(); if (f == 1) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); System.out.println(x); } }
  void g5() { int x = 0; a(); b(); c(); a(); b(); c(); a(); for (int i = 0; i < x; i++) { } }
  void g6() { int x = 0; a(); b(); c(); a(); b(); c(); a(); Runnable r = () -> System.out.println(x); }
  void g7() { int x = 0; for (int i = 0; i < 2; i++) { int q = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(q); } a(x); }
  void h() { a(); int x = 0; { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); } a(x); }
  void h2() { switch (f) { case 1: int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(x); } }
  void h3() { switch (f) { case 1 -> { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(x); } default -> { } } }
  void h4() { int x = 0; class L { } ; ; ; ; a(x); }
  void h5() { int x = 0; class L { int q() { return 1; } } class M { } class N { } class O { } a(x); }
  void h6() { try (java.io.Reader r = null) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(r); } catch (Exception e) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(e); } }
  void h7() { for (int i = 0; ; ) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(i); } }
  void h8(int p) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(p); }
  void h9(Object o) { if (o instanceof String s) { a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(s); } }
  UsageDistances() { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(x); }
  { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(x); }
  static { int x = 0; System.out.println(); System.out.println(); System.out.println(); System.out.println(); System.out.println(x); }
  Runnable r = () -> { int x = 0; a(); b(); c(); a(); b(); c(); a(); d(); a(); b(); c(); a(); b(); c(); a(); d(); a(x); };
  void i() { int x = 0; a(); b(); c(); a(); b(); c(); a(); int y = x; a(y); }
  void i2() { int x = 0; a(); b(); c(); a(); b(); c(); a(); x++; }
  void i3() { int x = 0; a(); b(); c(); a(); b(); c(); a(); x += 1; }
  void i4() { int x = 0; x = 1; a(); b(); c(); a(); b(); c(); a(); a(x); }
  void i5() { int x; if (f == 1) x = 1; else x = 2; a(); b(); c(); a(); b(); c(); a(); a(x); }
  void i6() { int x = 0; a(); b(); c(); a(); b(); c(); a(); synchronized (this) { a(x); } }
  void i7() { int x = 0; a(); b(); c(); a(); b(); c(); a(); return; }
  int i8() { int x = 0; a(); b(); c(); a(); b(); c(); a(); return x; }
  void i9() { int[] x = new int[1]; a(); b(); c(); a(); b(); c(); a(); x[0] = 1; }
  void a(Object... o) { } void b() { } void c(int a) { }
}
