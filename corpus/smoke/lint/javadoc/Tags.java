package com.example.smoke.lint.javadoc;

/** Type. */
public class Tags {
  /** No space before tag.
   * @param a x
   */
  void a1(int a) {}

  /**
   * Blank before tags.
   *
   * @param a x
   * @return y
   */
  int a2(int a) { return 1; }

  /**
   * No blank before tags.
   * @param a x
   *
   * @return y
   * @throws Exception z
   */
  int a3(int a) throws Exception { return 1; }

  /**
   * @param a only tags
   * @return y
   */
  int a4(int a) { return 1; }

  /** @return single line tag */
  int a5() { return 1; }

  /**
   * Order.
   *
   * @return y
   * @param a x
   * @deprecated d
   * @throws Exception z
   * @see Object
   * @since 1
   * @author me
   * @version 2
   * @serial s
   * @exception RuntimeException r
   * @custom c
   */
  int a6(int a) throws Exception { return 1; }

  /**
   * Empty descriptions.
   *
   * @param a
   * @return
   * @throws Exception
   * @deprecated
   * @see
   * @since
   * @author
   */
  int a7(int a) throws Exception { return 1; }

  /**
   * Continuation indentation.
   *
   * @param a first line
   * continued at 0
   * @param b first line
   *  continued at 1
   * @param c first line
   *    continued at 4
   * @param d first line
   *     continued at 5
   * @return something
   *   at 3
   *
   *    after blank at 4
   * @throws Exception
   *       when
   * broken
   */
  int a8(int a, int b, int c, int d) throws Exception { return 1; }

  /** Single line with tag. @return x */
  int a9() { return 1; }

  /** Single line.   */
  int a10;

  /** @deprecated single tag only */
  int a11;

  /** {@inheritDoc} */
  int a12;

  /** Text {@code x} then @see inline-at. */
  int a13;

  void pos() {
    /**
     * Wrong position
     * @param x no
     * @return
     * continued
     */
    int x;
  }
}
