import java.util.*;
import org.jetbrains.annotations.*;
class ModifierOrder2 {
  strictfp native void a();
  native synchronized void b();
  synchronized final void c() { }
  native strictfp void c2();
  interface I { strictfp default void d() { } default strictfp void e() { } static strictfp void e3() { } abstract default void z(); default abstract void z(); }
  volatile final int f = 1;
  final volatile int g = 1;
  sealed static class H permits I2 { } static non-sealed class I2 extends H { } strictfp final class J { }
  sealed final class K1 permits A { }
  final sealed class K2 permits A { }
  sealed strictfp class K3 permits A { }
  strictfp sealed class K4 permits A { }
  abstract sealed class K5 permits A { }
  abstract static class K6 { }
  abstract final class K7 { }
  final abstract class K8 { }
  non-sealed abstract class K9 extends A { }
  void p(final @Deprecated int x, final @SuppressWarnings("a") int y) { final @Deprecated int z; final @Foo int w; for (final @Deprecated int q : r) { } try (final @Deprecated R r = null) { } catch (final @Deprecated E e) { } }
  public ModifierOrder2() { }
  public @Deprecated ModifierOrder2(int a) { }
  public @Foo ModifierOrder2(int a, int b) { }
  private @Foo class X { }
  public @Foo void v() { }
  public @NotNull Object nn;
  public @Nullable void nv() { }
  public static @Foo Object @Bar [] arr;
  enum E { @Deprecated A, B }
  record R(@Deprecated int a, @Foo int b) { public @Deprecated R { } }
  { }
  static { }
  @Foo @Bar public static @Baz int m1;
  @Foo public @Bar static int m2;
  public @Foo <T> void m3() { }
  public @Foo <T> T m4() { return null; }
  public <T> @Deprecated T m5() { return null; }
  public @Foo java.util.List<String> m6() { return null; }
  public java.util.@Foo List<String> m7() { return null; }
}
@Foo public @Bar class Z { }
