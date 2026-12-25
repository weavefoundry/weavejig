/** @author me
 */
package com.example.smoke.lint.checkstyle;
/** x */
public class AuthorTags {
  /** @author Me You */
  class A1 { }
  /** @author me */
  class A2 { }
  /** @author */
  class A3 { }
  /** x
   * @author me
   * @author You Me
   * @author he
   */
  class A4 { }
  class A5 { }
  /** @author You
   *   Me */
  class A6 { }
  /** @author: Me You */
  class A7 { }
  /** {@author Me You} */
  class A8 { }
  /** see @author Me You */
  class A9 { }
  /**
   * @author   Me You
   */
  @A public
  class B1 { }
  /** @authors Me You */
  class B2 { }
  /** x */
  interface B3 { }
  /** x */
  enum B4 { /** x */ B4A }
  /** x */
  @interface B5 { /** x */ int v(); }
  /** x */
  record B6(int x) { /** x */ B6 { } }
  /** x */
  AuthorTags() { }
  /** x */
  void m() { /** x */ class L { } }
  /** x */
  int f;
  /** @Author me you */
  class B7 { }
  /** @author me {@code you}
   * @since 1 */
  class B8 { }
  /** @author me <b>you</b> */
  class B9 { }
  /** x <b> y
    * @foo  */
  class C1 { }
  /** */
  class C2 { }
  /* x */
  class C3 { }
  /** x */ // y
  class C4 { }
  /** x */
  /** @author me you */
  class C5 { }
}
