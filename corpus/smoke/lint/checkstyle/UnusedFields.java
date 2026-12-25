package com.example.smoke.lint.checkstyle;
import java.io.Serial;
import x.Y.Anno;
public class UnusedFields {
  private int a1;
  private int a2 = 1;
  private int a3; void m3() { foo(a3); }
  private int a4; void m4() { this.a4 = 1; }
  private int a5; void m5() { a5 = 1; }
  private int a6; void m6() { x.a6 = 1; }
  private int a7; void m7() { a7(); }
  private int a8; void m8() { x.a8(); }
  private int a9; void m9(int a9) { foo(a9); }
  private int b1; void n1() { int b1 = 1; }
  private int b2; void n2() { int b2 = 1; foo(b2); }
  private int b3; void n3() { int b3 = 1; foo(this.b3); }
  private int b4; void n4() { a5++; b4++; }
  private int b5; void n5() { foo(b5::x); }
  private int b6; class I6 { void m() { foo(b6); } }
  private int b7; class I7 { int b7; void m() { foo(b7); } }
  private int b8; void n8() { foo(b8.x); b8[1] = 1; }
  private int b9, c1 = 1; void n9() { foo(c1); }
  private static final long serialVersionUID = 1L;
  @Serial private static final int c2 = 1;
  @java.io.Serial private static final int c3 = 1;
  @Other private int c4;
  @Anno private int c5;
  private static final int C6 = 1;
  private int c7 = 1, c8 = c7;
  private int c9; Object p = "c9";
  @A(d1) int d2; private int d1;
  private int d3; { d3 = 1; }
  private Runnable d4 = () -> foo(d4);
  private int d5; void o5() { UnusedFields.this.d5 = 1; }
  private int d6; void o6() { new UnusedFields().d6 = 1; }
  private int d7; void o7() { foo(d7 -> d7); }
  private int d8; void o8() { new X() { int d8; void y() { d8 = 1; } }; }
  private int d9; void o9() { switch (x) { case d9: } }
  private int e1; e1 q1;
  private int e2; void q2() { e2: for (;;) { } }
  private int e3; void q3() { new e3(); }
  private int e4; void e4() { }
  private int e5; /** {@link #e5} */ int e6;
  class In { private int f1; private int f2; void m() { f2 = 1; } }
  void r1() { new In().f1 = 1; }
  static class In2 { private int f3; } int f4 = f3;
  enum E { A; private int f5; private int f6; void m() { f6 = 1; } }
  record R(int x) { private static int f7; }
  interface W { int f8 = 1; }
  void r2() { class L { private int f9; } new X() { private int g1; }; }
  private int g2; void r3() { for (int g2 : x) { } }
  private int g4; void r4() { try { } catch (E g4) { g4.x(); } }
  private int g5; void r5(int g5) { this.g5 = g5; }
  private int g6; void r6(int g6) { this.x.g6 = 1; }
  private int g7; void r7() { super.g7 = 1; }
  private int g8; void r8() { if (o instanceof X g8) { foo(g8); } }
}
class U2 { private int h1; void m() { foo(a1); } }
