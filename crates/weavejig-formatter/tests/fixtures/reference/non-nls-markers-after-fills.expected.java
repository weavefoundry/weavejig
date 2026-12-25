class A {
  void f() {
    a(
        "x" + //$NON-NLS-1$
            b);
    a(
        c,
        "x" + //$NON-NLS-1$
            b);
    a(
        "x" + b + //$NON-NLS-1$
            b);
    a(
        "x" + b + //$NON-NLS-1$
            b + //$NON-NLS-1$
            c);
    String s =
        "x" + //$NON-NLS-1$
            b;
    String s =
        "x" + b.c("x") + //$NON-NLS-1$
            b;
    return "x" + //$NON-NLS-1$
        b;
  }
}

class B {
  void f() {
    a(
        b, c, //$NON-NLS-1$
        d);
    a(
        b,
        c,
        "xxxxxxxxxxxxxxxxxxxxxxxxxx",
        "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
        "zzzzzzzzzzzzzz",
        1, //$NON-NLS-1$
        d);
    int[] a = {
      1, 2, //$NON-NLS-1$
      3, 4
    };
    a(
        "%d %s",
        a, //$NON-NLS-1$
        b);
    a(
        "%d %s %f",
        a, b, //$NON-NLS-1$
        b);
  }
}

class C {
  void f() {
    a(
        "%d %s %f",
        a,
        b,
        cccccccccccccccc, // x
        b);
    a(
        "%d %s %f %d %s %f %d %s %f %d %s %f %d %s %f %d %s %f %d %s %f %d %s",
        a, b, cccccccccccccccccccc);
    a(
        "%d %s",
        aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa,
        aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa);
    a(
        "%d %s %d %s",
        aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa,
        aaaaaaaa, aaaaaaaa, aaaaaaaa, aaaaaaaa);
  }
}
