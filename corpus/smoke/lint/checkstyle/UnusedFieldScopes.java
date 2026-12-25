package com.example.smoke.lint.checkstyle;
public class UnusedFieldScopes {
  static class A1<T> { private int a; } void m1(A1<String> x) { x.a = 1; }
  static class A2 { private int b; } void m2(UnusedFieldScopes.A2 x) { x.b = 1; }
  static class A3 { private int c; } void m3(A3[] x) { x.c = 1; }
  static class A4 { private int d; } void m4() { for (String x : y) { x.d = 1; } }
  static class A5 { private int e; } void m5() { for (A5 x : y) { x.e = 1; } }
  static class A6 { private int f; } void m6() { if (o instanceof A6 x) { x.f = 1; } }
  static class A7 { private int g; } void m7() { if (o instanceof String x) { x.g = 1; } }
  static class A8 { private int h; } void m8() { foo((String x) -> x.h); }
  static class A9 { private int i; } void m9() { foo((x) -> x.i); }
  static class B1 { private int j; } void n1() { foo(x -> x.j); }
  static class B2 { private int k; } void n2() { try { } catch (String x) { x.k = 1; } }
  static class B3 { private int l; } void n3() { try (String x = y) { x.l = 1; } }
  static class B4 { private int m; } void n4() { for (String x = y;;) { x.m = 1; } }
  static class B5 { private int n; } void n5(String... x) { x.n = 1; }
  static class B6 { private int o; } UnusedFieldScopes(String x) { x.o = 1; }
  static class B7 { private int p; } void n7(String x) { new Object() { void p() { x.p = 1; } }; }
  static class B8 { private int q; } void n8() { { String x; } x.q = 1; }
  static class B9 { private int r; } void n9(String x) { (x).r = 1; }
  static class C1 { private int s; } void o1(String x) { x.s.t = 1; }
  static class C2 { private int t; } void o2(String x) { x.y.t = 1; }
  static class C3 { private int u; static class C4 { private int u; void o3() { u = 1; } } }
  static class C5 { private int v; static class C6 extends C5 { void o3() { v = 1; } } }
  static class C7 { private int w; } void o7() { String x; for (;;) { x.w = 1; } }
  static class C8 { private int y; } void o8(C7 x) { foo(x -> x.y); }
  static class C9 { private int z; } void o9(final java.lang.String x) { x.z = 1; }
  static class D1 { private int a1; } static class D2 { void p(D2 x) { x.a1 = 1; } }
  static class D3 { private int a2; } static class D4 extends D3 { } void p1(D4 x) { x.a2 = 1; }
  private int q1; class D5 { private int q2; void z() { q1 = 1; } } { q2 = 1; }
  private int q3; void z1(int q3) { this.q3 = 1; } private int q4; void z2(int q4) { q4 = 1; }
  private int q5; void z3() { int q5; { q5 = 1; } } private int q6; void z4() { { int q6; } q6 = 1; }
  private int q7; void z5() { foo(q7 -> q7); } private int q8; void z6() { for (int q8 : x) { q8 = 1; } }
  private int q9; void z7() { q9 = 1; int q9; } private int r1; void z8() { try { } catch (E r1) { r1 = 1; } }
  private int r2; void y1() { try (E r2 = x) { r2 = 1; } } private int r3; void y2() { if (x instanceof E r3) { r3 = 1; } }
  private int r4; void y3() { switch (x) { case 1: int r4; break; case 2: r4 = 1; } } private int r5; class T { int r5; void m() { r5 = 1; } }
  private int r6; class T2 { private int r6; void m() { r6 = 1; } } private int r7; Object r8 = new Object() { int r7; { r7 = 1; } };
  private int r9; void y4() { foo((int r9) -> r9); } private int s1; void y5() { foo((s1, y) -> s1); }
  private int s2; void y6() { Object s2 = new Object() { int s2 = 1; { s2 = 1; } }; } private int s3; enum Q { s3; { s3 = 1; } }
}
record U4(int r) { private static int r7; void m(U4 x) { x.r7 = 1; } U4 { r = 1; } }
