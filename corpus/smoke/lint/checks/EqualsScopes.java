package com.example.smoke.lint.checks;

public class EqualsScopes extends Base {
  String f; Object g; java.lang.String q; CharSequence cs; String[] arr; final String fin = "x";
  static String st;
  void m(String p, Object po, final String fp, String... va) {
    boolean b;
    b = unknown.equals("x");
    b = inherited.equals("x");
    b = f.equals("x");
    b = g.equals("x");
    b = q.equals("x");
    b = cs.equals("x");
    b = arr.equals("x");
    b = fin.equals("x");
    b = st.equals("x");
    b = p.equals("x");
    b = po.equals("x");
    b = fp.equals("x");
    b = va.equals("x");
    var v = "v";
    b = v.equals("x");
    Object f = null;
    b = f.equals("x");
    b = this.f.equals("x");
    String later;
    b = declaredLater.equals("x");
    String declaredLater = "d";
    b = declaredLater.equals("x");
    for (String it : arr) { b = it.equals("x"); }
    for (Object it : arr) { b = it.equals("x"); }
    for (int i = 0; i < 1; i++) { String in = ""; b = in.equals("x"); }
    try { } catch (Exception e) { b = e.equals("x"); }
    try (java.io.Reader r = null) { b = r.equals("x"); } catch (Exception e) { }
    if (po instanceof String ps) { b = ps.equals("x"); }
    Runnable run = () -> { String lam = ""; boolean c = lam.equals("x") || p.equals("y"); };
    java.util.function.Function<String, Boolean> fn = s -> s.equals("x");
    java.util.function.Function<String, Boolean> fn2 = (String s) -> s.equals("x");
    b = EqualsScopes.st.equals("x");
    b = n.EqualsScopes.st.equals("x");
    b = Other.st.equals("x");
    b = this.g.equals("x");
    b = super.inherited.equals("x");
    b = EqualsScopes.this.f.equals("x");
    b = p.equals(b ? "x" : "y");
    b = p.equals(f = "x");
    b = p.equals(p = "x");
    b = p.equals("x".trim());
    b = p.equals("a" + 1 + p);
    b = p.equals(1 + "a");
    b = p.equals(p + p);
    b = p.equals((p + "a"));
    b = p.equalsIgnoreCase(p + "a");
    switch (p) { case "a": b = p.equals("x"); }
  }
  class In { Object f; void m() { boolean b = f.equals("x"); boolean c = st.equals("x"); boolean d = q.equals("x"); } }
  static class SIn { void m() { boolean b = f.equals("x"); } String f; }
  void m2() { boolean b = f.equals("x"); String f; }
  Object o2 = new Object() { String af; boolean x() { return af.equals("x") && f.equals("y"); } };
  String late; boolean init = late.equals("x") && lateDeclared.equals("y"); String lateDeclared;
  enum E { A; String ef; boolean x() { return ef.equals("x"); } }
  interface I { String C = "c"; default boolean x() { return C.equals("x"); } }
  record R(String rc, Object ro) { boolean x() { return rc.equals("x") && ro.equals("y"); } }
}
class Base { String inherited; }
class Other { static String st; }
