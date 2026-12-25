class A {
  void f() {
    a("x"); // $NON-NLS-1$
    a("x"); // $NON-NLS-1$ //$NON-NLS-2$
    a("x"); // $NON-NLS-1$//$NON-NLS-2$
    a("x"); // $NON-NLS-1$ x
    a("x"); // $NON-NLS-2$
    a("x"); // $NON-NLS-x$
    a("x"); // $NON-NLS$
    a("x"); // $NON-NLS-10$ //$NON-NLS-11$ y
    a(b); // $NON-NLS-1$
    a(
        "x" //$NON-NLS-1$
            + b);
    a(
        "x", //$NON-NLS-1$ //$NON-NLS-2$
        b);
    a(
        "x" //$NON-NLS-1$ //$NON-NLS-2$
            + b);
    a(
        "x", //$NON-NLS-1$//$NON-NLS-2$
        b);
    a(
        "x", //$NON-NLS-1$//$NON-NLS-2$//$NON-NLS-3$
        b);
    a(
        "x" + //$NON-NLS-1$ //$NON-NLS-2$
            b);
    a(
        "x" + //$NON-NLS-1$ x
            b);
    a(
        "x" + //$NON-NLS-1$ // x
            b);
    a(
        "x" + //$NON-NLS-1$   //$NON-NLS-2$
            b);
    a(
        "x" + //$NON-NLS-1$ $NON-NLS-2$
            b);
    a(
        "x" + //$NON-NLS-1$x //$NON-NLS-2$
            b);
    a(
        "x" + //$NON-NLS-1$ //$NON-NLS-2$x
            b);
    //$NON-NLS-1$ //$NON-NLS-2$
    a();
    //$NON-NLS-1$
  }
}
