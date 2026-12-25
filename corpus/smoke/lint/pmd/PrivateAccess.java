package a;
import java.util.function.*;
class PrivateAccess {
  private int f; private static int sf; private static final int K = 1; private static final String S = "s"; private final int nk = foo(); private final int nk2 = 3; private static final Object O = null; private static final int K2 = foo();
  private void m() { } private static void sm() { } private int g() { return 1; }
  private PrivateAccess() { } private PrivateAccess(int i) { } PrivateAccess(long l) { }
  int own() { return f + sf + K; }
  class Inner {
    private int x; private void ix() { } private Inner() { }
    void a() { f = 1; int b = f; f++; PrivateAccess.this.f = 2; sf = 3; PrivateAccess.sf = 4; b = K; b = nk; b = nk2; Object s = S; s = O; b = K2; m(); PrivateAccess.this.m(); sm(); PrivateAccess.sm(); g(); }
    void b() { new PrivateAccess(); new PrivateAccess(1); new PrivateAccess(1L); x = 1; ix(); }
    void c() { Runnable r = () -> m(); Runnable q = PrivateAccess::sm; Runnable p = PrivateAccess.this::m; Supplier<PrivateAccess> z = PrivateAccess::new; }
  }
  void t(Inner i) { i.x = 1; int y = i.x; i.ix(); new Inner(); this.new Inner(); new Inner().x = 2; i.x++; }
  void an() { new Runnable() { public void run() { f = 1; m(); new PrivateAccess(); } }; Runnable r = () -> { f = 1; m(); }; }
  void loc() { class L { private int y; private L() { } void q() { f = 1; } } L l = new L(); l.y = 1; }
  enum E { A { void p() { h(); } }; private void h() { } private int e; private E() { } void p() { PrivateAccess.sf = 1; } }
  static class N { private static int n; private N() { } private N(int i) { this(); } static class NN { int c = n; N o = new N(); } }
  static class Sub extends N { Sub() { super(1); } }
  static class Sub2 extends PrivateAccess { Sub2() { super(1); } void z() { sm(); super.m(); } }
  interface If { int z = sf; }
  N an2 = new N() { }; N nw = new N(); int ne = N.n + E.A.e;
}
class Top { private int t; private Top() { } }
class Top2 { Object o = new PrivateAccess(1L); }
