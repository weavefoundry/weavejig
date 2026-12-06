package com.example.smoke.lint.takeover;

/** I. */
interface AtclauseOrderTargets {
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  <T> T m1(int a);
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  public <T> T m2(int a);
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  int m3(int a);
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  @Deprecated <T> T m4(int a);
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.util.List<String> m5(int a);
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  int[] m6(int a);
}
/** C. */
class AOC<T> {
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  <U> AOC(int a) {}
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  <U> U m1(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  T m2(int a) { return null; }
  /**
   * F.
   *
   * @return x
   * @param a y
   */
  java.util.Map<String, T> f;
  /**
   * F.
   *
   * @return x
   * @param a y
   */
  int[] g;
  /**
   * F.
   *
   * @return x
   * @param a y
   */
  T[] h;
  /**
   * F.
   *
   * @return x
   * @param a y
   */
  java.lang.String s;
}
/** D. */
class AOD {
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.util.List<String> m1(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.util.Map.Entry<java.lang.String, String> m2(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.lang.String[] m3(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.util.List<java.lang.String> m4(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  final java.lang.String m5(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  @Deprecated java.lang.String m6(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  void m7(int a) { }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  AOD(int a) { }
}
/**
 * M.
 *
 * @return x
 * @param a y
 */
class AOE<T> {
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  java.util.List<String>[] m1(int a) { return null; }
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  class In<U> {}
  /**
   * M.
   *
   * @return x
   * @param a y
   */
  <U> void m2(int a) {}
}
