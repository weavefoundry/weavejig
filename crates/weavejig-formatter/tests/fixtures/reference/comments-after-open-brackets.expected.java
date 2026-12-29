class A {
  void f() {
    f(
        /*a*/
        b, c);
    f(
        /*a*/
        b);
    f(
        /*a*/
        /* b */
        b);
    f(/*a*//* b */ b);
    f(
        /*a*/
        b,
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    g(
        (
            /*a*/
            b,
            c) -> d);
    try (
    /*a*/
    B b = c) {}
    try (
        /*a*/
        B b = c;
        B d = c) {}
    for (
    /*a*/
    B b : c) {}
    for (
        /*a*/
        int i = 0;
        ; ) {}
    int[] b = {
        /*a*/
      1, 2
    };
    synchronized (
        /*a*/
        b) {
    }
    return (
    /*a*/
    b);
  }

  void f(B b, /*a*/ B c) {}

  void f(
      /*a*/
      B... c) {}

  void f(
      /*a*/
      A this) {}

  <T, /*a*/ B> void f() {}

  <
          /*a*/
          B>
      void f() {}

  Map<
          /*a*/
          B>
      f() {}

  Map<A, /*a*/ B> f() {}
}

record B(
    /*a*/
    int a) {}

record B(/*a*/ int a) {}

@C(
    /*a*/
    a)
class C {
  @C(
      /*a*/
      a = 1)
  int b;
}
