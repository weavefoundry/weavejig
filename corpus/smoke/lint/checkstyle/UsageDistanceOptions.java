package com.example.smoke.lint.checkstyle;
public class UsageDistanceOptions {
  void a1() { int ab = 1; foo(); foo(); foo(); foo(); foo(ab); }
  void a2() { int abc = 1; foo(); foo(); foo(); foo(); foo(abc); }
  void a3() { final int d = 1; foo(); foo(); foo(); foo(); foo(d); }
  void a4() {
    @A
    int
      d = 1,
      e = 2; foo(); foo(); foo(); foo(); foo(d, e); }
  void a5() { int d = 1; foo(); foo(); foo(d); int e = 1; foo(); foo(); foo(); foo(e); }
  void a6() { int d[] = 1; foo(); foo(); foo(); foo(d); }
  void a7() { int d = 1; foo(); foo(); foo(); record R(int d) { } }
  void a8() { int d = 1; foo(); foo(); foo(); interface R { int f(int d); } }
  void a9() { int u = 1; foo(); foo(); foo(); foo(u); }
}
