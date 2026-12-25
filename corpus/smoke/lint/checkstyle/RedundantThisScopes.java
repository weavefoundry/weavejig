package com.example.smoke.lint.checkstyle;
public class RedundantThisScopes {
  int f, h, g, k; T2 n; static int sf;
  void a1() { new X() { void y() { this.f = 1; foo(); this.u = 1; } }; }
  void a2() { new X() { int z; void y() { this.z = 1; foo(); this.u = 1; } }; }
  void a3() { new X() { int z; void y() { this.z = 1; } void w(int z) { this.z = 1; } }; }
  void a4() { new X() { void y() { this.sf = 1; } }; }
  Object o1 = new X() { int z; void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } };
  Object o2 = new X() { int z = this.z; int y = this.f; { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } };
  void a5() { class L { int z; void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } } }
  void a6() { class L { void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } int z; } }
  class I { int z; void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } }
  class J { void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } }
  void a7() { new X() { void y() { new X() { void y() { this.z = 1; foo(); this.f = 1; foo(); this.u = 1; } }; } }; }
  void a8() { int f = 1; new X() { void y() { this.f = 1; } void w() { foo(); this.u = 1; } }; }
  void a9() { new X() { void y() { int v = 1; this.v = 1; } void w() { this.v = 1; } }; }
  void b1() { new X() { int y = this.u; { this.u = 1; } }; }
  void b2() { new X() { int z; int y = this.u; { this.z = 1; } }; }
  void b3() { new X() { int y = this.z; { this.z = 1; } int z; }; }
  void b4() { foo(() -> { this.f = 1; }); foo(() -> { int f = 1; this.f = 1; }); foo(() -> { this.f = 1; }); }
  enum E { A { int z; void y() { this.z = 1; foo(); this.k = 1; foo(); this.u = 1; } }; int k; }
  void b5() { enum F { A; int z; void y() { this.z = 1; } } record R(int z) { void y() { foo(this.z); } } interface W { default void y() { foo(this.z); } } }
  static class S { static class U { void y() { this.f = 1; foo(); this.z = 1; } } int z; }
  void b6(int z) { class L { int z; void y() { this.z = 1; } } }
  RedundantThisScopes() { new X() { int z; void y() { this.z = 1; } }; }
  { new X() { int z; void y() { this.z = 1; foo(); this.f = 1; } }; }
  void b7(int a) { { this.a = 1; } }
  void b8() { try { int a; } catch (E e) { int b; this.a = 1; } finally { int c; this.b = 1; foo(); this.a = 1; } this.c = 1; foo(); this.e = 1; }
  void b9() { if (q) { int a; } else { this.a = 1; } }
  void c1() { while (q) { int a; } foo(); this.a = 1; for (int i = 0;;) { } foo(); this.i = 1; do { int d; } while (this.d); }
  void c2() { switch (q) { case 1: int a; case 2: this.a = 1; } this.a = 1; }
  void c3() { switch (q) { case 1 -> { int a; } case 2 -> { this.a = 1; } } this.a = 1; }
  void c4() { foo((a, b) -> { this.a = 1; }); foo((int c) -> { this.c = 1; }); foo(); this.c = 1; foo(); this.a = 1; }
  void c5() { while (!(o instanceof X x)) { this.x = 1; } this.x = 1; }
  void c6() { foo(o instanceof X x && this.x); foo(); this.x = 1; }
  void c7() { if (o instanceof R(var x)) { this.x = 1; } foo(); this.x = 1; }
  void c8() { switch (o) { case X x -> this.x = 1; case R(var y) -> this.y = 1; default -> this.y = 1; } foo(); this.x = 1; }
  void c9() { { int a; { this.a = 1; } } foo(); this.a = 1; }
  void d1() { for (int a : q) { } foo(); this.a = 1; }
  void d2() { if (q) { for (int a : q) { } foo(); this.a = 1; } foo(); this.a = 1; }
  void d3() { synchronized (q) { int a; } foo(); this.a = 1; }
  void d4() { int a, b = this.a; }
  void d5() { int a = this.a; }
}
