/**
 * Package-ish.
 * @since 1
 * @author a
 */
package com.example.smoke.lint.javadoc;

/**
 * Type.
 * @since 1
 * @author a
 */
public class TagsMore {
  /**
   * Empty descriptions.
   *
   * @param a
   * @param b   
   * @param c x
   * @return
   * @throws Exception
   * @exception RuntimeException
   * @deprecated
   * @since
   * @author
   * @version
   * @serial
   * @custom
   * @param
   */
  int a7(int a, int b, int c) throws Exception { return 1; }

  /**
   * Next-line descriptions.
   *
   * @param a
   *     next line
   * @return
   *     next line
   * @deprecated
   *
   *     after blank
   * @throws Exception {@code x}
   * @throws RuntimeException <b>x</b>
   */
  int a8(int a) throws Exception { return 1; }

  /**
   * Order semantics.
   *
   * @throws Exception z
   * @param a x
   * @return y
   */
  int a9(int a) throws Exception { return 1; }

  /**
   * Field.
   * @since 1
   * @author a
   */
  int f;

  /** Enum. */
  enum E {
    /**
     * Const.
     * @since 1
     * @author a
     */
    A
  }

  /**
   * Anno.
   * @since 1
   * @author a
   */
  @interface An {
    /**
     * Member.
     * @since 1
     * @author a
     */
    int v();
  }

  /**
   * Record.
   * @since 1
   * @author a
   */
  record R() {
    /**
     * Compact.
     * @since 1
     * @author a
     */
    R {}
  }

  /**
   * Iface.
   * @since 1
   * @author a
   */
  interface I {}

  /**
   * Ctor.
   * @since 1
   * @author a
   */
  TagsMore() {}

  /**
   * Indented tag.
   *
   *   @param a first
   *     at 5 total
   *       at 7 total
   * @return x
   *     <pre>
   * code
   *     </pre>
   * @throws Exception {@code
   * x}
   *
   */
  int ind(int a) throws Exception { return 1; }

  /**
     No asterisks.

     @param a first
     continued same indent
         continued deeper
   */
  void noStars(int a) {}
}
