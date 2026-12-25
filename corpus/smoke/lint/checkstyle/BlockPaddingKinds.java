package com.example.smoke.lint.checkstyle;
class BlockPaddingKinds {
  BlockPaddingKinds() {
    a();
  }
  void m() {
    if (x) {
      a();
    } else {
      b();
    }
    if (x)
      a();
    else if (y) {
      b();
    }
    for (;;) {
      a();
    }
    for (int i : x) {
      a();
    }
    while (x) {
      a();
    }
    do {
      a();
    } while (x);
    try (A a = b) {
      a();
    } catch (E e) {
      a();
    } finally {
      a();
    }
    switch (x) {
      case 1:
        a();
      case 2: {
        a();
      }
      default:
    }
    switch (x) {
      case 1 -> a();
      case 2 -> {
        a();
      }
      default -> { }
    }
    synchronized (x) {
      a();
    }
    Runnable r = () -> {
      a();
    };
    foo(x -> {
      a();
    });
    {
      a();
    }
    int[] x = new int[] {
      1
    };
    int[] y = {
      1, {
        2
      }
    };
    new Foo() {
      int x;
    };
    int s = switch (x) {
      case 1 -> 2;
    };
    if (x) { a(); }
    for (;;) { a(); }
    label: {
      a();
    }
    while (x);
    class L {
      int x;
    }
  }
  @A(x = {
    1
  })
  int z;
}
