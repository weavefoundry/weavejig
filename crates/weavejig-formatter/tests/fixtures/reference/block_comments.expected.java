class T {
  Map<Long /*brokerId*/, String /*address*/> map = new HashMap<>(1);
  Map<String /* a */> b;
  int[] a = {1 /* one */, 2 /* two */};

  /** Factory for creating threads. */
  int x;

  /** Share */
  int y;

  /** Hello */
  int z;

  /** Hello */
  int zz;

  void a() {
    /* NO-OP */
  }

  void b() {
    /* NO-OP */
  }

  void c() {
    /* NO-OP */ }

  void d() {
    /* NO-OP */
  }

  void e() {
    /* NO-OP */
    foo();
  }

  void f() {
    foo(
        /* isLTrim= */ false,
        /* isRTrim= */ true, /*x*/
        1, /*  y  */
        2,
        /* a b= */ 3, /*a=b*/
        4, /* a...= */
        5, /* a.b= */
        4);
    foo(1 /**/);
    foo(/**/ 1);
    int q /**/ = 1 /**/;
    foo(1) /* c */;
    foo(a /* c */[0]);
    foo(a /* c */.b /* d */.c());
    foo(a /* c */(1 /* d */));
    if (a /* c */) {}
    while (a /* c */) {}
  }

  static {
    int a = 1;
  }

  {
    int a = 1;
  }

  void g() {

    try {

      foo();

    } catch (Exception e) {

    }
    try {
      foo();
    } catch (Exception e) {

    } finally {

    }
    try {
    } catch (Exception e) {

    } catch (Error e) {

      foo();
    }
    if (a) {}
    if (a) {

    } else {

    }
    if (a) {

    } else { // c
      a();
    }
    for (; ; ) {}

    while (a) {

      a();
    }
    synchronized (a) {
    }
  }

  void h() {}
}
