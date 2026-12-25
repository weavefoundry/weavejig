package a;
import java.util.function.*;
class PrivateAccess2 {
  private static void ref() { } private void lam() { } private void ref2() { } private void sup() { } private void over(int a) { } private void over(String a) { } private void var(int... a) { } private void gen(Object o) { }
  private int inc; private int arr[]; private int a1, a2; private int asg; private int inh; private PrivateAccess2 self; private final String fs = "x"; private static final String SS = "a" + "b"; private static final long L1 = 1L << 3; private static final Integer BOX = 1; private static final int NEG = -1; private static final int REF = K; private static final int K = 1;
  private PrivateAccess2() { } private PrivateAccess2(String s) { } private PrivateAccess2(int i) { }
  private PrivateAccess2(long l) { } private PrivateAccess2(double d) { } private PrivateAccess2(Object... d) { }
  PrivateAccess2(char c) { this(1L); }
  class In {
    Runnable r = PrivateAccess2::ref; Runnable q = PrivateAccess2.this::ref2; 
    void a() { Runnable r = () -> lam(); over(1); var(1, 2); gen(""); inc++; arr[0] = 1; a2 = 1; asg += 1; self.self.a1 = 1; String z = fs + SS; long y = L1 + BOX + NEG + REF; }
  }
  static class Su extends PrivateAccess2 { Su() { super("a"); } void z() { super.sup(); inh = 1; } }
  static class Su2 extends PrivateAccess2 { Su2(int i) { super(1); } }
  Object o = new PrivateAccess2(1.0) { }; 
  static Object fac() { return new Object() { Object q = new PrivateAccess2(1, 2, 3); int unq = 1; }; }
  private class PriCls { int notPrivate; private int unused; }
  private interface PI { void x(); }
  void z(PriCls p) { p.notPrivate = 1; }
  static class Shadow { int inc; void m() { inc = 1; } private static class SS1 { private int qq; } static int w(SS1 s) { return s.qq; } }
}
class Ot { private int zz; class A { private int k; } class B { int m(A a) { return a.k; } } }
