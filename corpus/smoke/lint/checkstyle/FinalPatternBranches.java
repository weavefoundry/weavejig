package com.example.smoke.lint.checkstyle;
public class FinalPatternBranches {
  void k1(Object o) { if (o instanceof String s && (s = "") != null) { } }
  void k2(Object o) { if (!(o instanceof String s)) { } else { s = ""; } }
  void k3(Object o) { if (o instanceof String s) { } foo(); s = ""; }
  void k4(Object o) { if (o instanceof String s) { } for (;;) { s = ""; } }
  void k5(Object o) { if (o instanceof String s) { } foo(); if (q) { s = ""; } }
  void k6(Object o) { if (!(o instanceof String s)) { return; } foo(); s = ""; }
  void k7(Object o) { if (!(o instanceof String s)) { return; } for (;;) { s = ""; } }
  void k8(Object o) { if (!(o instanceof String s)) { return; } String t = ""; s = ""; }
  void k9(Object o) { if (!(o instanceof String s)) { return; } String t = s = ""; }
  void l1(Object o) { if (!(o instanceof String s)) { return; } while (q) { s = ""; } }
  void l2(Object o) { if (!(o instanceof String s)) { return; } try { s = ""; } finally { } }
  void l3(Object o) { if (!(o instanceof String s)) { return; } { s = ""; } }
  void l4(Object o) { if (!(o instanceof String s)) { return; } foo(() -> { s = ""; }); }
  void l6(Object o) { return o instanceof String s && (s = "") != null; }
  void l7(Object o) { return (o instanceof String s && (s = "") != null); }
  void l8(Object o) { if (q) { if (o instanceof String s) { } } else { s = ""; } }
  void l9(Object o) { if (o instanceof String s) { } if (q) { if (p) { s = ""; } } }
  void m1(Object o) { if (o instanceof String s) { } if (p) { foo(); } if (q) { s = ""; } }
  void m2(Object o) { if (o instanceof String s) { } if (p) { foo(); } s = ""; }
  void m3(Object o) { if (o instanceof String s) { } if (p) { foo(); } else { s = ""; } }
  void m4(Object o) { if (o instanceof String s) { for (;;) { while (q) { if (p) { s = ""; } } } } }
  void m5(Object o) { if (o instanceof String s) { } do { s = ""; } while (q); }
  void m6(Object o) { if (o instanceof String s) { } switch (q) { case 1: s = ""; } }
  void m7(Object o) { if (o instanceof String s) { } synchronized (q) { s = ""; } }
  void m9(Object o) { if (o instanceof String s) { } foo(s = ""); }
  void n1(Object o) { if (o instanceof String s) { } if ((s = "") != null) { } }
  void n2(Object o) { while (!(o instanceof String s)) { s = ""; } s = ""; }
  void n3(Object o) { for (int i = 0; o instanceof String s && (s = "") != null; i++) { s = ""; } }
  void n4(Object o) { boolean b = o instanceof String s ? (s = "") != null : true; }
  void n5(Object o) { switch (q) { case 1: if (!(o instanceof String s)) { return; } s = ""; } }
  void n6(Object o) { if (q) if (o instanceof String s) { } s = ""; }
  void n7(Object o) { if (o instanceof String s ? (q) : (s = "") == null) { } }
  void n8(Object o) { x = q ? (o instanceof String s ? 1 : 2) : (s = ""); }
  void n9(Object o) { if (o instanceof String s) { } foo(s, x -> { s = ""; }); }
}
