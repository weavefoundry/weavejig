class X {
  /// a   0
  int a;

  /// a 1
  int b;

  /// a 2 a 3
  int c;

  void h() {}
  /// a   4

  void i() {}
  /// a   5
  /// a   6

  void j() {
    /// a   7
    foo();
    /// a   8
  }
  /// a   9

  int d;

  /// a 10

  int e;

  enum E {
    A,
    /// a   11
    B
    /// a   12
    ,
    C,
    /// a   13
    /// a   14
    D;

    /// a 15
    int x;
  }

  class Y {}
  /// a   16

  class Z {
    int x;
    /// a   17
  }
}

/// a 18
class W {}
/// a   19
