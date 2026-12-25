class A {

  ////////////// modelkit state //////////////

  static final int A = 1;

  static final int B = 1;

  /// c

  final int c = 1;

  int d;
}

class B {
  static int A = 1;
  @Deprecated // typo, but
  static int B = 1;
  static int C;
  @Deprecated // typo, but
  public static final int D = 1;
  static int E;
  @Deprecated // typo, but
  static final int F = 1;
  static int G;
  @Deprecated // typo, but
  static int H = 1;
  static int I;
  @Deprecated // typo, but
  int J = 1;
  static int K;
}

class C {
  /*
   * a
   */

  private float a;
  private float b;

  /*
   *
   *
   *
   * a
   */

  private float a;
  private float b;
}
