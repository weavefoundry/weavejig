class A {
  static byte[][] brkPairs =
  // ^, ^
  {
    {2, 2}, {1, 3},
  };
  static byte[] a =
  // ^, ^
  {1, 2};
  static byte[] a = // ^, ^
      {1, 2};
  static byte[] a = /* c */ {1, 2};
  static byte[] a = /* c */ {1, 2};
  static byte[] a =
  /* c */
  {1, 2};
  static byte[][] a = /* c */ {{1, 2}, {3, 4}};
  static byte[][] a = /* c */ {{1, 2}, {3, 4}};
  static byte[][] a =
  /* c */ {
    {1, 2, 11111111111111111L, 111111111111111111L, 111111111111111111L},
    {3, 4, 11111111111111111L, 111111111111111111L, 111111111111111111L}
  };
  static byte[] a =
  /* c */ {
    1,
    2,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L,
    3,
    4,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L
  };
  static byte[] a =
  /* c */ {
    1,
    2,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L,
    3,
    4,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L,
  };
  static byte[] a =
  // c
  {
    1,
    2,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L,
    3,
    4,
    11111111111111111L,
    111111111111111111L,
    111111111111111111L,
  };
  static byte[] a =
      // c
      // d
      new byte[] {1, 2};
  static byte[] a =
  // c
  // d
  {1, 2};
  static byte[] a =
      // c
      1;

  void f() {
    byte[] a =
    // c
    {1, 2};
    String[][] a =
    /* a */ {
      {"a", "b"},
      {"c", "d"},
    };
    final Test tests[] =
        new Test[] {
          // a
          b,
        };
    Test[] tests =
        new Test[] {
          // a
          b,
        };
    Test[] tests = new Test[] {
          // a
        };
    Test[] tests = {
      // a
    };
    Test[] tests = {
      // a
      b,
    };
    tests =
        new Test[] {
          // a
          b,
        };
    org.bouncycastle.util.test.Test[] tests = new org.bouncycastle.util.test.Test[] {
          // a
        };
    org.bouncycastle.util.test.Test[] tests =
        new org.bouncycastle.util.test.Test[] {
          // a
          b
        };
    org.bouncycastle.util.test.Test[] tests =
        new org.bouncycastle.util.test.Test[] {
          b // a
        };
    org.bouncycastle.util.test.Test[] tests =
        new org.bouncycastle.util.test.Test[] {
          b, // a
        };
    org.bouncycastle.util.test.Test[] tests =
        new org.bouncycastle.util.test.Test[] {
          b, // a
          c
        };
    org.bouncycastle.util.test.Test[] tests =
        new org.bouncycastle.util.test.Test[] {
          b,
          // a
        };
    f(
        new Test[] {
          // a
        });
    f(
        a,
        new Test[] {
          // a
        });
    f(
        a,
        new Test[] {
          // a
          b
        });
    return new Test[] {
      // a
    };
    tests =
        new org.bouncycastle.util.test.Test[] {
          // a
        };
    final Test tests[] = new Test[] {b};
    final Test tests[] =
        new Test[] {
          b,
        };
    final Test tests[] =
        new Test[] {
          b, c,
        };
    final Test tests[] =
        new Test[] {
          b,
          // a
        };
    final Test tests[] = new Test[] { // a
        };
    final Test tests[] =
        new Test[] { // a
          b
        };
  }
}
