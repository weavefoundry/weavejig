class A {
  void f() {
    if (/*a */ b) {}
    if (/*a*/ b) {}
    if (/*a*/ b) {}
    if (/* a */ b) {}
    if (/* a */ b) {}
    if (/* a */ b) {}
    if (
    /* a */ b) {
      c();
    }
    if (
    /* a */ b > 0) {
      c();
    }
    if (x) {
    } else if (
    /* a */ b > 0) {
      c();
    }
    if (
    /* a && */ b > 0) {
      c();
    }
    if (
    /* a= */ b > 0) {
      c();
    }
    if (
    /* nParams > 0 && */ b) {
      c();
    }
    if (
    /* a a */ b) {
      c();
    }
    while (
    /* a a */ b) {
      c();
    }
    while (
    /* a */ b) {
      c();
    }
    while (
    /*a*/ b) {
      c();
    }
    if (
    /* aaaa */ b) {
      c();
    }
    if (
    /* aaaaa */ b) {
      c();
    }
    if (
    /* aaaaaa */ b) {
      c();
    }
    x((/* a && */ b));
    x(/* a && */ b);
    synchronized (/* a && */ b + c) {
    }
    try (/* a && */ B b = c) {}
    for (/* a && */ B b : c) {}
    for (/* a && */ int i = 0; ; ) {}
    try {
    } catch (/* a && */ B b) {
    }
    new X(/* a && */ b);
    x[ /* a && */b] = 1;
    super(/* a && */ b);
    x.y().z(/* a && */ b, 1);
  }

  A(/* a && */ int b) {}

  A(/* a && */ int b, int c) {}

  A(/* a && */ @B int b, int c) {}

  A(/* a */ @B int b, int c) {}

  A(/*a*/ @B int b, int c) {}

  A(
      /*a*/
      @B int b, int c) {}

  A(
      /*a*/
      int b, int c) {}

  void f(
      /*a*/
      @B int b, int c) {}

  void f(
      /*a a*/
      @B int b, int c) {}

  void f(
      /*a a*/
      int b, int c) {}
}
