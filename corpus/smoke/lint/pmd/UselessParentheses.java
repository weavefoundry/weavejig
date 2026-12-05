class UselessParentheses {
  int f; boolean bb; int[] arr; Object o; String s;
  int g(int x) { return x; }
  void m(int a, int b, int c, boolean p, boolean q) {
    int n = (a);
    n = (a + b);
    n = (a * 2) * 3;
    n = a * (2 * 3);
    n = (a * b) + c;
    n = a + (b * c);
    n = (a + b) * c;
    n = a - (b - c);
    n = a - (b + c);
    n = (a - b) - c;
    n = (a + b) + c;
    n = a + (b + c);
    n = (a + b) & c;
    n = a & (b + c);
    n = (a & b) | c;
    n = (a << 1) + b;
    n = a << (1 + b);
    n = (a + 1) << b;
    n = -(a);
    n = -(a + b);
    n = (-a) + b;
    n = (-a);
    n = (a++);
    n = (g(a));
    n = g((a));
    n = g((a + b));
    n = g((a), b);
    n = (f);
    n = (this.f);
    n = (arr[0]);
    n = arr[(a)];
    n = arr[(a + b)];
    n = (arr)[0];
    n = (p) ? a : b;
    n = (p && q) ? a : b;
    n = p ? (a) : b;
    n = p ? (a + b) : (b);
    n = p ? a : (q ? b : c);
    n = (p ? a : b) + 1;
    n = (int) (a);
    n = (int) (a + b);
    n = ((int) a) + b;
    n = ((a + b));
    n = ((a));
    boolean r = (p);
    r = (p && q);
    r = (p && q) || p;
    r = p || (p && q);
    r = (p || q) && p;
    r = (a == b) && p;
    r = (a == b) == p;
    r = (a == b) != (c == a);
    r = p == (a == b);
    r = (a > b) == p;
    r = (a + b) > c;
    r = a > (b + c);
    r = !(p);
    r = !(p && q);
    r = (!p) && q;
    r = (o instanceof String) && p;
    r = (o instanceof String);
    r = !(o instanceof String);
    r = (p) && (q);
    r = (a == b);
    r = ((a == b)) && p;
    s = ("a" + b);
    s = ("a" + b) + c;
    s = "a" + (b + c);
    s = "a" + (a * b);
    s = ("a") + b;
    s = (s).trim();
    s = ("a" + b).trim();
    s = ((String) o).trim();
    s = (s.trim()).trim();
    s = (new String()).trim();
    s = (new String());
    o = (Object) (s);
    if ((p)) {}
    if ((a > b)) {}
    while ((p)) {}
    for (int i = (0); (i < a); i = (i + 1)) {}
    return;
  }
  int r1(int a) { return (a); }
  int r2(int a, int b) { return (a + b); }
  boolean r3(int a, int b) { return (a == b); }
  Runnable l1 = () -> (f)++;
  java.util.function.IntSupplier l2 = () -> (f + 1);
  java.util.function.IntUnaryOperator l3 = (x) -> x;
  int[] ai = { (1), (1 + 2) };
  int sw(int a) { switch ((a)) { case (1): return (a += 1); default: return a = (a + 1); } }
  void asg(int a, int b) { a = (b = 3); a += (b); a = (b) + (a); int z = (a > b) ? a : b; z = (a) > b ? a : b; }
  void th() { throw (new RuntimeException()); }
  void sy() { synchronized ((o)) {} assert (bb); assert (f > 1) : ("m"); }
  @SuppressWarnings(("x")) void an() {}
}
