package com.example.smoke.lint.checkstyle;
public class FinalPatterns {
  void a1(Object o) { if (o instanceof String s) { foo(s); } }
  void a2(Object o) { if (o instanceof String s) { s.f = 1; } }
  void a3(Object o) { if (o instanceof int[] s) { s[0] = 1; } }
  void a4(Object o) { if (o instanceof String s) { this.s = s; } }
  void a5(Object o) { if (o instanceof String s) { (s) = ""; } }
  void a6(Object o) { if (o instanceof String s) { foo(s); } s = ""; }
  void a7(Object o) { if (o instanceof String s) { foo(s); } if (o instanceof String s) { s = ""; } }
  void a8(Object o) { if (o instanceof String s) { foo(s); } if (o instanceof String s) { foo(s); } }
  void a9(Object o) { if (o instanceof String s) { foo(s); } else if (o instanceof Integer s) { s = ""; } }
  void b1(Object o) { if (o instanceof String s) { x = s; } }
  void b2(Object o) { if (o instanceof String s) { Runnable r = () -> { s = ""; }; } }
  void b3(Object o) { if (o instanceof String s) { Runnable r = () -> { foo(s); }; } }
  void b4(Object o) { while (o instanceof String s) { s = ""; } }
  void b5(Object o) { while (!(o instanceof String s)) { } s = ""; }
  void b6(Object o) { boolean b = o instanceof String s && (s = "") != null; }
  void b7(Object o) { boolean b = o instanceof String s; { s = ""; } }
  void b8(Object o) { return o instanceof String s ? (s = "") : null; }
  void b9(Object o) { if (o instanceof String s) { s++; } }
  void c1(Object o) { if (o instanceof String s) { s += ""; } }
  void c2(Object o) { if (o instanceof String s) { new Object() { void m() { s = ""; } }; } }
  void c3(Object o) { if (o instanceof String s) { } } void c4() { s = ""; }
  void c5(Object o) { if (o instanceof String s && foo(o instanceof Integer i)) { s = ""; } }
  void c6(Object o) { if (o instanceof S(String s, String t)) { s = ""; } }
  void c7(Object o) { if (o instanceof S(String s, String t)) { t = ""; } }
  void c8(Object o) { for (;o instanceof String s;) { s = ""; } }
  void c9(Object o) { do { s = ""; } while (!(o instanceof String s)); s = ""; }
  boolean d1 = o instanceof String s && (s = "") != null;
  void d2(Object o) { if (o instanceof String s) { if (o == s) { s = ""; } } }
  void d3(Object o) { if (o instanceof String s) { for (;;) { s = ""; } } }
  void d4(Object o) { if (o instanceof String s) { try { s = ""; } finally {} } }
  void d5(Object o) { if (o instanceof String s) { x = s = ""; } }
  void d6(Object o) { if (o instanceof String s) { foo(s = ""); } }
  void d7(Object o) { if (o instanceof String s) { String y = s = ""; } }
  void d8(Object o) { if (o instanceof String s) { s >>= 1; } }
  void d9(Object o) { if (o instanceof String s) { s /= 1; s <<= 1; s |= 1; s &= 1; s ^= 1; s %= 1; s -= 1; s *= 1; s >>>= 1; } }
  void e1(Object o) { foo(o instanceof String s, s = ""); }
  void e2(Object o) { return o instanceof String s && foo(s); }
  void e3(Object o) { Runnable r = () -> { if (o instanceof String s) { s = ""; } }; }
  void e4(Object o) { switch (o) { default -> { if (o instanceof String s) { s = ""; } } } }
  void e5(Object o) { { if (!(o instanceof String s)) { return; } } s = ""; }
  void e6(Object o) { String s = ""; s = "a"; { if (o instanceof String s) { return; } } }
  void e7(Object o) { if (o instanceof String s) { String t = s; } String t = ""; t = "a"; }
  void e8(Object o) { if (o instanceof String s) { } if (o instanceof Integer s) { s = 1; } }
  void e9(Object o) { if (o instanceof String s) { foo(() -> { s = ""; }); } }
  void f1(Object o) { if (o instanceof String s) { x.s = ""; } }
  void f2(Object o) { if (o instanceof String s) { x[s] = ""; } }
  void f3(Object o) { if (o instanceof String s) { x(s).y = ""; } }
}
