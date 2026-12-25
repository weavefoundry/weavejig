class A {
  void f() {
    Foo[] x = {
      () -> {
            a();
          },
          b,
      () -> {
            a();
          },
          b,
    };
    Foo[] x = {
      new Foo() {
            int a;
          },
          b,
      new Foo() {
            int a;
          },
          b,
    };
    Foo[] x = {
      a,
          new Foo() {
            int a;
          },
      a,
          new Foo() {
            int a;
          },
    };
    Foo[] x = {
      f(
          new Foo() {
            int a;
          }),
      b,
      switch (a) {
        case 1 -> 2;
        default -> 3;
      },
      b,
    };
  }
}
