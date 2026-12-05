class SimplifyBooleanReturns3 {
  boolean f; Boolean boxed; Unknown u;
  boolean g() { return f; }
  Boolean gb() { return f; }
  boolean a1(int x, Object o) { if (o instanceof String) { return false; } return f; }
  boolean a2(int x) { if (f && g()) { return false; } return f; }
  boolean a3(int x) { if (f & g()) { return false; } return f; }
  boolean a4(int x) { if (g()) { return false; } return f; }
  boolean a5(int x) { if (x == 3) { return false; } return f; }
  boolean a6(int x) { if (!(x == 3)) { return false; } return f; }
  boolean a7(int x) { if (f || g()) { return false; } return true; }
  boolean a8(int x) { if (f || g()) { return true; } return false; }
  boolean a9(int x) { if (f ? g() : f) { return true; } return false; }
  boolean b1(int x) { if (f ? g() : f) { return false; } return true; }
  boolean b2(int x) { if (f = g()) { return true; } return false; }
  boolean b3(int x, Object o) { if (o instanceof String) { return false; } return true; }
  boolean b4(int x) { if (f && g()) { return false; } return true; }
  boolean c1(int x) { if (x > 0) { return boxed; } return false; }
  boolean c2(int x) { if (x > 0) { return gb(); } return false; }
  boolean c3(int x) { if (x > 0) { return u.foo(); } return false; }
  boolean c4(int x) { if (x > 0) { return boxed; } return true; }
  boolean c5(int x) { if (x > 0) { return false; } return boxed; }
  boolean c6(int x) { if (x > 0) { return false; } return gb(); }
  boolean c7(int x) { if (x > 0) { return true; } return boxed; }
  boolean c8(int x) { if (x > 0) { return f; } return false; }
  boolean c9(int x) { if (x > 0) { return x == 3; } return false; }
  boolean d1(int x) { if (x > 0) { return f | g(); } return false; }
  boolean d2(int x) { if (x > 0) { return true; } return f | g(); }
  boolean d3(int x) { if (x > 0) { return false; } return f ^ g(); }
  boolean d4(int x) { if (x > 0) { return !f; } return false; }
  boolean d5(int x) { if (x > 0) { return (f || g()); } return false; }
  boolean d6(int x) { if (x > 0) { return true; } return (f || g()); }
  boolean d7(int x) { if ((x > 0 || f)) { return g(); } return false; }
  boolean d8(int x) { if ((x > 0)) { return false; } return g(); }
  Boolean e1(int x) { if (x > 0) { return true; } return null; }
  boolean e2(int x) { if (x > 0) { return true; } throw new RuntimeException(); }
  int e3(int x) { if (x > 0) { return 1; } return 0; }
  boolean e4(int x) { if (x > 0) { return true; } else { x++; return false; } }
  boolean e5(int x) { if (x > 0) return true; else { return false; } }
  boolean e6(int x) { for (;;) { if (x > 0) { return true; } return false; } }
  boolean e7(int x) { try { if (x > 0) { return true; } return false; } finally { } }
  boolean e8(int x) { if (x > 0) { return true; } /* c */ return false; }
}
