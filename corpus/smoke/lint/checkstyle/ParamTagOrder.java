package com.example.smoke.lint.checkstyle;
/** @param <B> b
 * @param <A> a */
public class ParamTagOrder<A, B> {
  /**
   * @param b b
   * @param a a
   * @param c c
   */
  void a1(int a, int b, int c) { }
  /**
   * @param c b
   * @param b a
   * @param a c
   */
  void a2(int a, int b, int c) { }
  /**
   * @param a b
   * @param <T> a
   */
  <T> void a3(int a) { }
  /**
   * @param c b
   * @param a a
   * @param b a
   */
  void a4(int a, int b, int c) { }
  /**
   * @param c b
   * @param x a
   * @param b a
   * @param b a
   * @param
   * @param a
   */
  void a5(int a, int b, int c) { }
  /**
   * @param c b
   * @param a
   */
  ParamTagOrder(int a, int b, int c) { }
  /**
   * @param b b
   * @param a b
   * @param <T> b
   */
  record R<T>(int a, int b) {
    /**
     * @param b b
     * @param a b
     */
    R { }
  }
  /** @param <V> a
   * @param <U> b */
  interface I<U, V> { }
  /** @param b a
   * @param a b */
  int f;
  /**
   * @param b
   *     multi
   * line {@code x}
   * @return x
   * @param a b
   */
  int a6(int a, int b) { }
  /**
   * @param b b
   * @param a b
   */
  // c
  void a7(int a, int b) { }
  /** x */
  /**
   * @param b b
   * @param a b
   */
  @A void a8(int a, int b) { }
  void m() {
    /**
     * @param <B> b
     * @param <A> b
     */
    class L<A, B> { }
  }
  /**
   * @param b b
   * @param a, b
   * @param a. b
   */
  void a9(int a, int b) { }
  /**
   * @param T b
   * @param a b
   * @param <T b
   */
  <T> void b1(int a, int T) { }
  /** <p>unclosed <b> x
   * @param b b
   * @param a b
   */
  void b2(int a, int b) { }
  /** @param b b
   * @param a b */ void b3(int a, int b) { }
  /**
   * @param c b
   * @param a a
   * @param b a
   * @param a a
   */
  void b4(int a, int b, int c) { }
  /**
   * @param b b
   * @param c b
   * @param a a
   * @param d a
   * @param c a
   */
  void b5(int a, int b, int c, int d) { }
}
