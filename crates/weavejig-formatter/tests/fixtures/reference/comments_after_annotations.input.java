class T {
  @A

  /** x */
  void a();

  @A

  /** x */
  A b();

  @A

  /** x */
  public A b();

  @A

  /** x */
  int c;

  @A

  /* x */
  int c;

  @A

  // x

  A c();

  @A

  // x

  A c;

  @A(a)

  /** x */

  <T> A c();

  @A(a)

  /** x */
  T() {}

  @A

  /** x */
  class B {}
}
