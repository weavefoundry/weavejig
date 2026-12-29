package com.example.smoke.lint.checkstyle;
import com.google.common.annotations.VisibleForTesting;
@VisibleForTesting
public class AnnotatedVisibility {
  @VisibleForTesting public int a;
  @VisibleForTesting private int b;
  @VisibleForTesting protected int c;
  @VisibleForTesting int d;
  @VisibleForTesting
  public void m() { @VisibleForTesting int x; }
  @VisibleForTesting private void n() { }
  @VisibleForTesting public AnnotatedVisibility() { }
  @com.google.common.annotations.VisibleForTesting public int e;
  @foo.VisibleForTesting public int f;
  public @VisibleForTesting int g;
  @VisibleForTesting() public int h;
  @VisibleForTesting public interface I { @VisibleForTesting void m(); @VisibleForTesting int X = 1; @VisibleForTesting class In { } @VisibleForTesting private void p() { } @VisibleForTesting default void q() { } }
  @VisibleForTesting public enum E { @VisibleForTesting A; @VisibleForTesting E() { } }
  @VisibleForTesting public @interface An { @VisibleForTesting int x(); @VisibleForTesting int Y = 1; }
  @VisibleForTesting public record R(@VisibleForTesting int x) { @VisibleForTesting public R { } }
  @VisibleForTesting public int i, j;
  @Foo @VisibleForTesting public int k;
  void z(@VisibleForTesting int p) { @VisibleForTesting class L { @VisibleForTesting public int m; } for (@VisibleForTesting int q : x) { } }
  Object o = new Object() { @VisibleForTesting public int m; };
}
@VisibleForTesting class Two { }
