import java.util.*;
abstract public class ModifierOrder {
  static public int a;
  public static final int b = 1;
  final static public int c = 1;
  @Deprecated public int d;
  public @Deprecated int e;
  public @Nullable Object f;
  public @Nullable static Object g;
  public static @Override Object h() { return null; }
  @Override public @Deprecated final Object i() { return null; }
  synchronized public void j() { }
  final @SuppressWarnings("x") int k = 1;
  volatile transient int l;
  transient volatile private int m;
  strictfp static void n() { }
  native public static void o();
  static abstract class P { protected abstract void q(); abstract protected void r(); }
  interface S { default public void t() { } static public void u() { } abstract void v(); }
  void w(final @Nullable Object x, @Nullable final Object y) { final @Nullable Object z = null; @Nullable final Object z2 = null; }
  private @Foo(1) int aa;
  sealed public interface T permits U { }
  non-sealed static class U implements T { }
  static sealed abstract class V permits W { }
  static final class W extends V { }
  public
  static
  @Foo
  int bb;
  final public enum X { }
  public synchronized static void cc() { }
  public static @Nullable @Foo Object dd;
  @Foo public static @Nullable final Object ee = null;
  private @Generated static @Foo int ff;
  <T2> @Foo T2 gg() { return null; }
  public @FunctionalInterface interface Fi { void f(); }
  public @java.lang.Deprecated void hh() { }
  public @SafeVarargs static void ii(int... a) { }
  public @Tann Object jj; 
  public @Dann Object kk;
  @Tann static public Object ll;
}
@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE) @interface Tann { }
@java.lang.annotation.Target(java.lang.annotation.ElementType.METHOD) @interface Dann { }
