/** @return x
 * @throws X y
 * @exception X y
 * @author x
 * @param x x
 * @version 1
 * @since 1
 * @uses x
 * @provides x
 * @deprecated x
 * @see x */
package com.example.smoke.lint.checkstyle;
/** @return x
 * @throws X y
 * @exception X y
 * @author x
 * @param x x
 * @version 1
 * @since 1
 * @uses x
 * @provides x
 * @see x */
public class InappropriateTags {
  /** @return x
   * @throws X y
   * @exception X y
   * @author x
   * @param x x
   * @version 1
   * @since 1
   * @uses x
   * @provides x
   * @serial x
   * @hidden
   * @custom x
   * {@return x}
   * @see x */
  int a;
  /** @return x
   * @throws X y
   * @author x */
  enum E { /** @return x
   * @throws X y
   * @author x */ A }
  /** @return x
   * @throws X y */
  void m() { /** @return x
   * @throws X y */ class L { }
   /** @return x
   * @throws X y */ int l; }
  /** @return x */
  @interface A { /** @return x
   * @throws X y */ int v(); /** @return x
   * @throws X y */ int w = 1; }
  /** @return x */
  record R(int x) { }
  /** @return x */
  interface I { }
  /** @return x */
  static { }
  /** @return */
  int b, c;
  /** @return x */
  java.util.List d;
  /** @throws */
  int e;
  /** @author */
  int f;
}
