package pmd;

class SimplifiedTernary {
  void m(boolean a, boolean b, Object o) {
    int x = false ? 1 : 2;
    String s = true ? "a" : "b";
    Object p = (true) ? o : null;
    boolean c = !true ? a : b;
    boolean d = a ? true : null;
    Boolean e = a ? Boolean.TRUE : b;
  }
  void n(Object o) {
    Object p = true ? o : null;
    Object q = false ? null : null;
  }
}
