import com.google.common.annotations.VisibleForTesting;
class ModifierOrder3 {
  public @Nullable
     @Deprecated Object a;
  public
     @Deprecated @Nullable Object b;
  @Foo
  public
  static
    @Deprecated void d() { }
  @Foo
  public
    @Foo static void e() { }
  public @VisibleForTesting Object f;
  public @Foo("x") Object g;
  public final @interface Q { @Deprecated int a(); public @Deprecated int b(); }
  public
  @Tann
  static Object ll;
  @Deprecated
  @Tann
  Object ll2;
  @Tann
  @Deprecated
  Object ll3;
}
@java.lang.annotation.Target({java.lang.annotation.ElementType.TYPE_USE, java.lang.annotation.ElementType.METHOD}) @interface Tann { }
