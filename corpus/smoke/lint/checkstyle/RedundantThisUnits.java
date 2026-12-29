package com.example.smoke.lint.checkstyle;
public class RedundantThisUnits {
  int f, h, g, k; RedundantThisUnits n;
  void a1(int f) { this.f = f; if (this.h > 1) { } }
  void a2(int f) { this.f = f; while (this.h > 1) { } }
  void a3(int f) { this.f = f; foo(() -> this.h); }
  void a4(int f) { foo(this.h, () -> { this.f = f; }); }
  void a5(int f) { foo(this.h, () -> this.f); }
  void a6(int f) { this.f = f; for (int i = this.h; i < this.h; i += this.h) { } }
  void a7(int f) { if (this.f > 1) { } this.h = 1; }
  void a8(int f) { if (this.f > 1) this.h = 1; }
  void a9(int f) { if (this.f > 1) { this.h = 1; } }
  void b1(int f) { if (this.f > 1 && this.h > 1) { } }
  void b2(int f) { if (q) this.f = f; else this.h = 1; }
  void b3(int f) { if (q) this.f = f; this.h = 1; }
  void b4(int f) { switch (q) { case 1: this.f = f; case 2: this.h = 1; this.g = 1; } }
  void b5(int f) { switch (q) { case 1: this.f = f; this.h = 1; this.g = 1; } }
  void b6(int f) { switch (q) { case 1 -> this.f = f; case 2 -> this.h = 1; } }
  void b7(int f) { return this.f; } void b8(int g) { this.f = 1; }
  void b9(int f) { this.f = f; try { this.h = 1; } finally { this.h = 1; } this.h = 1; }
  void c1(int f) { this.f = f; { this.h = 1; } this.h = 1; }
  void c2(int f) { { this.f = f; } this.h = 1; }
  void c3(int f) { this.h = 1; x: this.f = f; this.g = 1; }
  void c4(int f) { this.f = f; x: this.h = 1; }
  void c5(int f) { this.f = f; throw this.h; }
  void c6(int f) { this.f = f; assert this.h; }
  void c7(int f) { this.f = f; synchronized (this.h) { } }
  void c8(int f) { this.f = f; switch (this.h) { } }
  void c9(int f) { this.f = f; try (X x = this.h) { } }
  void d1(int f) { this.f = f; do { } while (this.h); }
  void d2(int f) { this.f = f; for (X x : this.h) { } }
  void d3(int f) { for (X x : this.f) { } this.h = 1; }
  void d4(int f) { while (this.f) { } this.h = 1; }
  void d5(int f) { do { } while (this.f); this.h = 1; }
  void d6(int f) { switch (this.f) { case 1: this.h = 1; } this.h = 1; }
  void d7(int f) { int x = this.f; this.h = 1; int y = 2; this.g = 1; }
  void d8(int f) { return new X() { int y = this.f; int z = this.h; void w() { this.f = f; this.g = 1; } }; }
  void d9(int f) { this.f = f; class L { int y = this.h; } this.h = 1; }
  void e1(int f) { this.f = f; new X() { void y() { this.m(); } }; this.h = 1; }
  void e2(int f) { RedundantThisUnits.this.f = f; this.h = 1; }
  void e3(int f) { this.n.f = f; this.h = 1; }
  void e4(int f) { this.f.n.h = f; this.h = 1; }
  void e5(int f) { this.f(); this.h = 1; }
  void e6(int f) { x.f = f; this.h = 1; }
  void e7(int f) { foo(this.f); foo(this.f); this.h = 1; }
  void e8(int f) { foo(x -> { this.f = f; }); this.h = 1; }
  void e9(int f) { int a = 1, b = this.f, c = 2; int d = this.h; }
  void f1(int f) { int a = this.f, b = 1, c = this.h; int d = this.h; }
  void f2(int f) { int a = this.f, b = 1; int d = this.h; }
  void f3(int f) { foo(this.f); this.h = 1; }
  int f4(int f) { return switch (q) { case 1: this.f = 1; yield this.h; default: yield this.h; }; }
  void f5(int f) { foo(switch (this.f) { case 1 -> this.h; default -> { this.h = 1; yield 1; } }); }
  void f6(int f) { foo(x -> { return this.h; }, this.f); }
  void f7(int f) { this.f = 1; break; } int f8 = 1; int f9 = this.h;
  void g1(int f) { this.f = f; this.h = foo(() -> { this.g = 1; this.f = f; }); }
  void g2(int f) { this.f = f; if (q) this.h = 1; }
  void g3(int f) { this.f = f; while (q) this.h = 1; }
  void g4(int f) { this.f = f; for (;;) this.h = 1; }
  void g5(int f) { this.f = f; if (q) { } else this.h = 1; }
  void g6(int f) { if (this.h > 1) this.f = f; }
  void g7(int f) { while (this.h > 1) this.f = f; }
  void g8(int f) { if (this.f > 1) { } else if (this.h > 1) { } this.h = 1; }
  void g9(int f) { this.m(this.f); this.m(this.h); this.m(); this.m(1); }
}
