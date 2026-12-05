public class UnnecessaryModifier {
  public interface I {
    public abstract void a();
    public void b();
    abstract void c();
    void d();
    public default void e() {}
    public static void f() {}
    private void g() {}
    public static final int X = 0;
    static int Y = 0;
    final int Z = 0;
    int W = 0;
    public static class N {}
    static interface J {}
    public enum E { A }
    class Plain {}
    public record R() {}
    static @interface An {}
  }
  public @interface A {
    public abstract int v();
    public static final int X = 0;
    int w();
    public static class N {}
  }
  public static interface NI {}
  static enum NE { A; private NE() {} }
  static record NR() {}
  static class NC {}
  static @interface NA {}
  private final void pf() {}
  private static final void psf() {}
  static final void sf() {}
  final void f() {}
  static final class FC {
    final void m() {}
    public final void n() {}
    static final void s() {}
    private final void p() {}
    final int field = 1;
  }
  enum En {
    A { final void x() {} };
    final void m() {}
    public final static void s() {}
    private En() {}
    En(int x) {}
  }
  record Rec(int a) {
    final void m() {}
    public final int a() { return a; }
    static final void s() {}
  }
  Object anon = new Object() {
    final void m() {}
    public final String toString() { return ""; }
  };
  void t() throws Exception {
    try (final java.io.Closeable c = null) {}
    final class Local { final void m() {} }
    class Local2 { final void m() {} }
    enum LE { A }
    interface LI {}
    record LR() {}
  }
  sealed interface S permits S1 {}
  final class S1 implements S { final void m() {} }
  strictfp class SF { strictfp void m() {} }
  interface K { public static interface L { public void m(); } }
  @FunctionalInterface public interface F { public abstract void run(); }
  abstract static class Ab { abstract void m(); final void n() {} }
  private static final class PFC { final void m() {} }
  final static class Inner { @SafeVarargs final void v(Object... o) {} private final @SafeVarargs void w(Object... o) {} }
  @SafeVarargs private final void sv(Object... o) {}
}
