package layout;

import java.util.*;

@Deprecated class Ann1 { }
@Deprecated @SuppressWarnings("x") class Ann2 { }
@SuppressWarnings("x") class Ann3 { }
@Deprecated
class Ann4 { }
@Deprecated
@SuppressWarnings("x")
class Ann5 { }
  @Deprecated
class Ann6 { }
@Deprecated
  class Ann7 { }
@Deprecated()
class Ann8 { }
@Deprecated() class Ann9 { }
@Deprecated @SuppressWarnings("x")
class Ann10 { }
@Deprecated
@SuppressWarnings("x") class Ann11 { }
public @Deprecated class Ann12 { }
public
@Deprecated class Ann13 { }
@Deprecated public class Annotations {
  @Deprecated int f1;
  @Deprecated @SuppressWarnings("x") int f2;
  @SuppressWarnings("x") int f3;
  @Deprecated
  int f4;
    @Deprecated
  int f5;
  @Deprecated
    int f6;
  private @Deprecated int f7;
  @Deprecated private int f8;
  @Deprecated private
  int f9;
  @Deprecated final @SuppressWarnings("x") int f10 = 1;
  @SuppressWarnings("x") @Deprecated
  int f11;
  @SuppressWarnings(
      "x") int f12;
  @SuppressWarnings(
      "x")
  int f13;
  @Deprecated /* c */ int f14;
  /** Doc. */ @Deprecated int f15;
  @Deprecated int f16, f17;
  @Deprecated void m1() { }
  @Deprecated @SuppressWarnings("x") void m2() { }
  @SuppressWarnings("x") void m3() { }
  @Deprecated
  void m4() { }
   @Deprecated
  void m5() { }
  @Deprecated
  @SuppressWarnings("x")
   void m6() { }
  @Deprecated public
  void m7() { }
  public @Deprecated void m8() { }
  @Deprecated <T> void m9() { }
  @Deprecated
  <T> void m10() { }
  @Deprecated List<String> m11() { return null; }
  @SuppressWarnings("x") List<String> m12() { return null; }
  @Deprecated Annotations() { }
  @SuppressWarnings("x") Annotations(int a) { }
  @Deprecated
  Annotations(int a, int b) { }
  @Deprecated @SuppressWarnings("x")
  Annotations(int a, int b, int c) { }
  void params(@Deprecated int a, @SuppressWarnings("x") int b, @Deprecated @SuppressWarnings("x") int c,
      @Deprecated
      int d) {
    @Deprecated int local;
    @Deprecated @SuppressWarnings("x") int local2;
    @SuppressWarnings("x")
      int local3;
    for (@Deprecated @SuppressWarnings("x") int i = 0; i < 1; i++) { }
    try (@Deprecated @SuppressWarnings("x") AutoCloseable c = null) { } catch (@Deprecated @SuppressWarnings("x") Exception e) { }
    Runnable r = new Runnable() { @Override @Deprecated public void run() { } @Deprecated @SuppressWarnings("x") int af; };
    java.util.function.BiFunction<Integer, Integer, Integer> f = (@Deprecated @SuppressWarnings("x") Integer p, @Deprecated Integer q) -> p;
    class Local { @Deprecated @SuppressWarnings("x") int lf; @SuppressWarnings("x") void lm() { } }
  }
  enum E {
    @Deprecated A,
    @Deprecated @SuppressWarnings("x") B,
    @SuppressWarnings("x") C,
    @Deprecated
    D,
      @Deprecated
    F;
    @Deprecated E() { }
  }
  @Deprecated enum E2 { A }
  @SuppressWarnings("x") enum E3 { A }
  @Deprecated interface I { @Deprecated void m(); @SuppressWarnings("x") int F = 1; }
  @SuppressWarnings("x") interface I2 { }
  @Deprecated @interface A1 { @Deprecated int v(); @SuppressWarnings("x") int w() default 1; }
  @SuppressWarnings("x") @interface A2 { }
  @Deprecated record R(@Deprecated int a, @SuppressWarnings("x") int b) { @Deprecated R { } @SuppressWarnings("x") R(int a) { this(a, 1); } }
  @SuppressWarnings("x") record R2() { }
  static { }
  List<@Deprecated String> typeUse; @Deprecated int same1; @SuppressWarnings("x") int same2;
  int @Deprecated [] arr;
  @Deprecated
  // comment
  int f20;
  @Deprecated
  /** Doc. */
  int f21;
  @Deprecated

  int f22;
	@Deprecated
  int f23;
  @java.lang.Deprecated int f24;
  @java.lang.SuppressWarnings("x") int f25;
  @SuppressWarnings({"x"}) int f26;
  @SuppressWarnings(value = "x") int f27;
  @Deprecated @Deprecated2 int f28;
  @Deprecated2() int f29;
  @interface Deprecated2 { }
}
