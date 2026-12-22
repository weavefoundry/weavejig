package layout;

class CurlyWraps {
  public
  void w1() {
  }
  public
  void w2()
  {
  }
  @Deprecated public
  void w3() {
  }
  @Deprecated
  public void w4() {
  }
  @SuppressWarnings(
      "x")
  public void w5() {
  }
  <T>
  void w6() {
  }
  void w7(int a,
      int b,
      int c) {
  }
  void w8(int a,
      int b,
      int c)
  {
  }
  void w9(
  ) {
  }
  @Deprecated void w10()
  {
  }
  @Deprecated void
      w11() {
  }
  void wrapStmts(int x, Object o) {
    Object a = new Object(
        ) {
    };
    Object b = new Object(
        )
    {
    };
    Object c =
        new Object() {
    };
    Object d =
        new Object()
    {
    };
    Runnable r =
        () -> {
    };
    Runnable r2 = (
        ) -> {
    };
    Runnable r3 = () ->
    {
    };
    Runnable r4 = (
        ) ->

    {
    };
    if (x > 0) {
    } else
    {
    }
    if (x > 0) {
    } else if (x > 1
        && x < 2) {
    }
    switch (x) {
      case 1,
          2: {
      }
      case 3,
          4:
      {
      }
      default:
    }
    switch (x) {
      case 1,
          2 -> {
      }
      case 3,
          4 ->
      {
      }
      default -> { }
    }
    for (int i = 0;
        i < 1;
        i++) {
    }
    for (int i = 0;
        i < 1;
        i++)
    {
    }
    while (x
        > 0) { }
    try {
    } catch (RuntimeException
        | Error e) {
    } finally
    {
    }
    synchronized (
        o) {
    }
    do {
    } while (x > 0);
    if (x > 0)

    {
    }
    if (x > 0) // c
    {
    }
    if (x > 0)
    // c
    {
    }
  }
  enum WE {
    A(
        1) {
    },
    B(
        2)
    {
    },
    C
    {
    };
    WE() { } WE(int x) { }
  }
  static
  {
  }
  class
      Inner {
  }
  @Deprecated
  class
      Inner2
  {
  }
  @Deprecated class Inner3
  {
  }
  @Deprecated static final class Inner4
      extends Object {
  }
  record Rw(int a,
      int b) {
    Rw
    {
    }
  }
  CurlyWraps(int a,
      int b) throws Exception {
  }
  @Deprecated
  CurlyWraps()
  {
  }
}
