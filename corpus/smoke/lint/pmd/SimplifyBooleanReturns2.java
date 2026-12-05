import java.util.List;
class SimplifyBooleanReturns2 {
  boolean f; Boolean boxed; Unknown u;
  boolean g() { return f; }
  Boolean gb() { return f; }
  static boolean sg(int x) { return x > 0; }
  boolean a1(int x) { if (x > 0) { return true; } return u.foo(); }
  boolean a2(int x, List<String> l) { if (x > 0) { return true; } return l.isEmpty(); }
  boolean a3(int x, String s) { if (x > 0) { return true; } return s.isEmpty(); }
  boolean a4(int x) { if (x > 0) { return true; } return gb(); }
  boolean a5(int x) { if (x > 0) { return true; } return this.g(); }
  boolean a6(int x) { if (x > 0) { return true; } return SimplifyBooleanReturns2.sg(x); }
  boolean a7(int x) { if (x > 0) { return true; } return sg(x); }
  boolean a8(int x) { if (x > 0) { return true; } return unknown(x); }
  boolean a9(int x) { if (x > 0) { return true; } return Unknown.bar(x); }
  boolean b1(int x) { if (x > 0) { return false; } return f; }
  boolean b2(int x) { if (x > 0) { return false; } return f && g(); }
  boolean b3(int x) { if (x > 0) { return false; } return f || g(); }
  boolean b4(int x) { if (x > 0) { return false; } return x == 3; }
  boolean b5(int x) { if (x > 0) { return false; } return !f; }
  boolean b6(int x) { if (x > 0) { return false; } return (f || g()); }
  boolean b7(int x) { if (x > 0) { return false; } return f ? g() : f; }
  boolean b8(int x, Object o) { if (x > 0) { return false; } return o instanceof String; }
  boolean c1(int x) { if (x > 0) { return true; } return f ? g() : f; }
  boolean c2(int x) { if (x > 0) { return true; } return f && g(); }
  boolean c3(int x) { if (x > 0) { return true; } return f = g(); }
  boolean d1(int x) { if (x > 0) { return f || g(); } return false; }
  boolean d2(int x) { if (x > 0) { return f && g(); } return false; }
  boolean d3(int x) { if (x > 0) { return f ? g() : f; } return false; }
  boolean d4(int x) { if (x > 0) { return f || g(); } return true; }
  boolean d5(int x) { if (x > 0) { return f && g(); } return true; }
  boolean d6(int x) { if (x > 0) { return f; } return true; }
  boolean e1(int x) { if (x > 0 || f) { return false; } return g(); }
  boolean e2(int x) { if (x > 0 || f) { return g(); } return false; }
  boolean e3(int x) { if (x > 0 && f) { return g(); } return false; }
  boolean e4(int x) { if (f ? g() : f) { return g(); } return false; }
  boolean e5(int x) { if (x > 0 || f) { return true; } return g(); }
  boolean e6(int x) { if (f) { return false; } return true; }
  boolean e7(int x) { if (!f) { return false; } return true; }
  boolean e8(int x) { if (f) { return false; } return false; }
  boolean e9(int x) { if (f = g()) { return false; } return g(); }
  boolean h1(int x) { if (x > 0) { return true; } else { return boxed; } }
  boolean h2(int x, boolean p) { if (x > 0) { return true; } return p; }
  boolean h3(int x) { boolean loc = g(); if (x > 0) { return true; } return loc; }
  boolean h4(int x) { var loc = g(); if (x > 0) { return true; } return loc; }
  boolean h5(int x, boolean[] arr) { if (x > 0) { return true; } return arr[0]; }
  boolean h6(int x) { if (x > 0) { return true; } return this.f; }
  boolean h7(int x) { if (x > 0) { return true; } return u.f; }
  boolean h8(int x) { if (x > 0) { return true; } return (boolean) boxed; }
  boolean h9(int x) { if (x > 0) { return true; } return Boolean.TRUE; }
  boolean i1(int x) { if (x > 0) { return true; } return Boolean.parseBoolean("x"); }
  boolean i2(int x) { if (x > 0) return true; else if (x < 0) return false; else return g(); }
  boolean i3(int x) { if (x > 0) { return true; } else return false; }
  boolean i4(int x) { if (x > 0) { { return true; } } return false; }
  boolean i5(int x) { if (x > 0) { return true; } ; return false; }
  boolean i6(int x) { lab: if (x > 0) { return true; } return false; }
}
