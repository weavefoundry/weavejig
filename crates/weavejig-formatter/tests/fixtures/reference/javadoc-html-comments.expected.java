class A {
  /**
   * First.
   * <!--
   *
   * text in comment
   * -->
   */
  int a;

  /**
   * First.
   * <!-- x
   *
   * text in comment -->
   * foo
   */
  int b;

  /**
   * First.
   * <!-- x
   * text
   *   indented
   * -->
   * foo
   */
  int c;

  /**
   * <!--
   * text
   *   indented
   * -->
   */
  int d;

  /** <!-- short --> */
  int e;

  /**
   * First.
   * <!-- x
   *
   *   text in comment
   * -->
   *
   * <p>Foo
   */
  int f;

  /**
   * First.
   * <!--
   *
   * text in comment
   * -->
   */
  int g;
}
