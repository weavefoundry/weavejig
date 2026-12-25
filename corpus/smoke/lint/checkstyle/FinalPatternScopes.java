package com.example.smoke.lint.checkstyle;
public class FinalPatternScopes {
  void a9(Object o) { if (o instanceof String s) { foo(s); } else if (o instanceof Integer s) { s = ""; } }
  void c6(Object o) { if (o instanceof S(String s, String t)) { s = ""; } }
  void c7(Object o) { if (o instanceof S(String s, String t)) { t = ""; } }
  void g1(Object o) { if (!(o instanceof String s)) { s = ""; } }
  void g2(Object o) { if (o instanceof String s && q) { s = ""; } }
  void g3(Object o) { if (q && o instanceof String s) { s = ""; } }
  void g4(Object o) { if ((o instanceof String s)) { s = ""; } }
  void g5(Object o) { if (!(o instanceof String s)) { return; } s = ""; }
  void g6(Object o) { return !(o instanceof String s) ? null : (s = ""); }
  void g7(Object o) { x = o instanceof String s ? (s = "") : null; }
  void g8(Object o) { if (o instanceof String s || q) { s = ""; } }
  void g9(Object o) { if (o instanceof String s) { } else { s = ""; } }
  void h1(Object o) { if (o instanceof String s) { } foo(); for (;;) { s = ""; } }
  void h2(Object o) { s = ""; if (o instanceof String s) { } }
  void h3(Object o) { { if (o instanceof String s) { } } s = ""; }
  void h4(Object o) { if (o instanceof String s) s = ""; }
  void h5(Object o) { if (q) { } else if (o instanceof String s) s = ""; }
  void h6(Object o) { if (q) { } else if (o instanceof String s) { } s = ""; }
  void h7(Object o) { if (o instanceof String s ? s == (s = "") : q) { } }
  void h8(Object o) { if (o instanceof S(S(String s, var u), String t)) { t = ""; s = ""; } }
  void h9(Object o) { if (o instanceof String s ? q : q) { s = ""; } }
  void i1(Object o) { foo(o instanceof String s ? (s = "") : null); }
  void i2(Object o) { foo(o instanceof String s ? q && (s = "") : null); }
  void i3(Object o) { if ((o instanceof String s) == q) { s = ""; } }
  void i4(Object o) { if ((o instanceof String s) && q && p) { s = ""; } }
  void i5(Object o) { if (o instanceof String s) { foo(); } if (q) { s = ""; } }
  void i6(Object o) { return o instanceof String s && q ? (s = "") : null; }
  void i7(Object o) { if (o instanceof String s && s != null && s.x()) { s = ""; } }
  void i8(Object o) { if (o instanceof String s) { class A { String s; void m() { s = ""; } } } }
  void i9(Object o) { if (o instanceof String s) { foo((String s) -> { s = ""; }); } }
  void j1(Object o) { if (o instanceof String s) { return; } String s = ""; }
  void j2(Object o) { if (o instanceof String s) { return; } String s; s = ""; }
  void j3(Object o) { if (o instanceof String s) { for (String s : x) { } } }
}
