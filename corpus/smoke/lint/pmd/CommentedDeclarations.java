package a;
import java.io.*;
class CommentedDeclarations implements Serializable {
  int f1;
  /** doc */ int f2;
  /* block */ int f3;
  // line
  int f4;
  /// md
  int f5;
  private int f6, f7;
  private static final long serialVersionUID = 1L;
  static final long serialVersionUID2 = 1L;
  private static final ObjectStreamField[] serialPersistentFields = {};
  public void m1() { }
  void m2() { }
  private void m3() { }
  protected void m4() { }
  /** doc */ public void m5() { }
  // line
  public void m6() { }
  /* block */ public void m7() { }
  /// md
  public void m8() { }
  @Override public String toString() { return ""; }
  @Override protected void finalize() { }
  /** doc */ @Override public int hashCode() { return 0; }
  public boolean equals(Object o) { return true; }
  @java.lang.Override public CommentedDeclarations clone() { return null; }
  public CommentedDeclarations() { }
  protected CommentedDeclarations(int a) { }
  private CommentedDeclarations(long a) { }
  CommentedDeclarations(short a) { }
  /** doc */ public CommentedDeclarations(byte a) { }
  public int getF1() { return f1; }
  public void setF1(int f1) { this.f1 = f1; }
  public int getX() { return 1; }
  public int getF2() { foo(); return f2; }
  public boolean isF3() { return f3 == 1; }
  public int f1() { return f1; }
  public void setQ(int q) { }
  public CommentedDeclarations setF4(int f4) { this.f4 = f4; return this; }
  public int getNope() { return f1; }
  public void setF5(int x) { f5 = x; }
  public int getF6() { return this.f6; }
  class In1 { public void a() { } int z; }
  /** doc */ static class In2 { public In2() { } }
  interface In3 { void a(); int C = 1; default void b() { } private void c() { } static void d() { } /** doc */ void e(); class Q { } }
  enum En { A, /** x */ B; public void a() { } int q; }
  /** x */ enum En2 { A; }
  record Re(int a) { public Re { } public int a() { return a; } public Re(long q) { this((int) q); } static int s; void m() { } }
  @interface An { int a(); int B = 1; String c() default ""; }
  /** doc */
  @Deprecated
  int f8;
  @Deprecated
  /** doc */
  int f9;
  @Deprecated /** doc */ public int f10;
  /** doc */

  int f11;
  /** doc */ // other
  int f12;
  /** doc */ /* other */ int f13;
  /***/ int f14;
  /** */ int f15;
  /**/ int f16;
  int f17; /** trailing */
  int f18;
  public /** doc */ int f19;
  public static void main(String[] args) { Runnable r = new Runnable() { int an; public void run() { } }; class Loc { int l; public void q() { } } }
  static { }
  protected abstract static class Abs { protected abstract void a(); public abstract void b(); public native void c(); }
}
/** Doc. */
class Com2 { }
interface Com3 { }
enum Com4 { }
@interface Com5 { }
record Com6() { }
/** Doc. */
@Deprecated
public final class Com7 { }
