class LiteralsFirstInComparisons {
  static final String C = "c";
  final String F = "f";
  static String S = "s";
  final String G;
  static final String H = C + "x";
  static final String N = null;
  static final Object O = "o";
  static final String M = make();
  LiteralsFirstInComparisons other;
  LiteralsFirstInComparisons() { G = "g"; }
  static String make() { return ""; }
  boolean m(String x, Object o, Unknown u) {
    final String local = "l";
    String nonFinal = "n";
    final String later;
    later = "z";
    boolean r = x.equals("a");
    r |= x.equals(C);
    r |= x.equals(F);
    r |= x.equals(S);
    r |= x.equals(G);
    r |= x.equals(H);
    r |= x.equals(N);
    r |= x.equals(O);
    r |= x.equals(M);
    r |= x.equals(local);
    r |= x.equals(nonFinal);
    r |= x.equals(later);
    r |= x.equals(Unknown.FOO);
    r |= x.equals(Unknown.foo);
    r |= x.equals(u.foo);
    r |= x.equals(other.F);
    r |= x.equals(this.F);
    r |= x.equals(LiteralsFirstInComparisons.C);
    r |= x.equals("a" + "b");
    r |= x.equals("a" + C);
    r |= x.equals(("a"));
    r |= "a".equals(x);
    r |= "a".equals("b");
    r |= C.equals("b");
    r |= o.equals("a");
    r |= u.equals("a");
    r |= make().equals("a");
    r |= x.equalsIgnoreCase("a");
    r |= x.compareTo("a") > 0;
    r |= x.compareToIgnoreCase("a") > 0;
    r |= x.contentEquals("a");
    r |= x.equals("a", "b");
    r |= equals("a");
    r |= this.equals("a");
    r |= super.equals("a");
    r |= x.startsWith("a");
    r |= x.equals('a');
    r |= x.equals(1);
    r |= x.compareTo(C) > 0;
    r |= u.compareTo("a") > 0;
    r |= o.toString().contentEquals(C);
    r |= x.equals(x == null ? "a" : "b");
    r |= x.equals(null);
    r |= x.equals("""
      t""");
    return r;
  }
}
