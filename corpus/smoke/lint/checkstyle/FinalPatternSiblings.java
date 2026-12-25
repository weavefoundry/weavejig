package com.example.smoke.lint.checkstyle;
public class FinalPatternSiblings {
  void q1(Object o) { if (q) { while (o instanceof String s) { s = ""; } } }
  void q2(Object o) { if (q) { boolean b = o instanceof String s; s = ""; } }
  void q3(Object o) { return q ? o instanceof String s && p : (s = ""); }
  void q4(Object o) { if (q) { return o instanceof String s && (s = "") != null; } }
  void q5(Object o) { if (q) { boolean b = o instanceof String s; } s = ""; }
  void q6(Object o) { if (q) { } else { boolean b = o instanceof String s; s = ""; } }
  void q7(Object o) { return q ? foo(() -> { while (o instanceof String s) { s = ""; } }) : 1; }
  void q8(Object o) { foo(); { if (q) { foo(o instanceof String s, s = ""); } } }
  void q9(Object o) { if (q) { for (;;) { for (int i = 0; o instanceof String s; i++) { s = ""; } } } }
  void r1(Object o) { if (q) { new Object() { void m() { while (o instanceof String s) { s = ""; } } }; } }
  void r2(Object o) { if (q) { if (o instanceof String s) { foo(); } else { s = ""; } } }
  void r3(Object o) { if (q) { if (o instanceof String s) { foo(s); } foo(); s = ""; } }
  void r4(Object o) { if (q) { if (o instanceof String s) { foo(s); } } if (p) { s = ""; } }
  void r5(Object o) { if (o instanceof String s) { foo(s); } if (p) { for (String t : x) { s = ""; } } }
}
