package com.example.smoke.lint.checkstyle;
class TagComments {
  /** @author B
   * @throws B x
   * @throws A x */
  /** @author C
   * @throws B x
   * @throws A x */
  class A6 { }
  /** @author B
   * @throws B x
   * @throws A x */
  /** @author C
   * @throws B x
   * @throws A x */
  public class A7 { }
  /** @author B
   * @throws B x
   * @throws A x */
  /** @author C
   * @throws B x
   * @throws A x */
  void m() { }
  /** @author B
   * @throws B x
   * @throws A x */
  /** @author C
   * @throws B x
   * @throws A x */
  public void m2() { }
  /** @author B
   * @throws B x
   * @throws A x */
  // x
  /* y */
  class A8 { }
  /* y */
  /** @author B
   * @throws B x
   * @throws A x */
  class A9 { }
  // y
  /** @author B
   * @throws B x
   * @throws A x */
  class B1 { }
  /** @author B
   * @throws B x
   * @throws A x */
  <T> void n1() { }
  /** @author B
   * @throws B x
   * @throws A x */
  java.util.List n2() { }
  /** @author B
   * @throws B x
   * @throws A x */
  List<X> n3() { }
  /** @author B
   * @throws B x
   * @throws A x */
  int[] n4() { }
  /** @author B
   * @throws B x
   * @throws A x */
  a.B[] n5() { }
  /** @author B
   * @throws B x
   * @throws A x */
  TagComments() { }
  /** @author B
   * @throws B x
   * @throws A x */
  <T> TagComments(T x) { }
  /** @author B
   * @throws B x
   * @throws A x */
  @A <T> void n6() { }
  /** @author B
   * @throws B x
   * @throws A x */
  a.B<C> f1;
  /** @author B
   * @return
   * @throws A x */
  a.B f2;
  /** @author B
   * @throws B x
   * @throws A x */
  { }
  /** @author B
   * @throws B x
   * @throws A x */
}
