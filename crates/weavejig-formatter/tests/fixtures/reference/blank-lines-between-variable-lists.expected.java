class A {
  void f() {
    int a, b;

    int c, d;

    for (; ; ) {}
  }

  int a, b;

  // x
  int c, d;
  int e, f; // y
  int g, h; /* z */
  int i, j;
  /* z */

  int k, l;
  final int m[], n;
  int o[] = {1, 2}, p[] = {3};
  int q, r;
  Object
      s =
          new Object() {
            int a, b;
            int c, d;
          },
      t;
  int u, v;
  int w,
      // x
      x;
  int y, z;
}

interface B {
  int A = 1, B = 1;
  int C = 1, D = 1;
}

class C {
  @Deprecated
  static // y
  int H = 1;

  static int I;

  @Deprecated // y
  @Override
  int J = 1;

  static int K;
  @Deprecated @Override // y
  static int L = 1;
  static int M;

  @Deprecated // y
  @Override
  static int L = 1;

  static int M;
  @Deprecated
  /** y */
  static int N = 1;
  static int O;
  @Deprecated /* y */ static int N = 1;
  static int O;
  @Deprecated /* y */ static int N = 1;
  static int O;
  @Deprecated static /* y */ int N = 1;
  static int O;

  @Deprecated
  static final // y
  int N = 1;

  static int O;

  @Deprecated
  static // y
  final int N = 1;

  static int O;
  static // y
  final @Deprecated int N = 1;
  static int O;
}
