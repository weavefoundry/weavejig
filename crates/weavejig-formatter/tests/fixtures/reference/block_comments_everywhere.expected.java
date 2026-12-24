class T {
  int a; /* c1 */
  int b;
  int a /* c2 */;
  int b;
  @A /* c3 */ int d;

  @A(/* c3 */ 1)
  int d;

  private /* c4 */ static /* c5 */ int /* c6 */ e /* c7 */ = /* c8 */ 1 /* c9 */;
  List</* c10 */ A /* c11 */, /* c12 */ B /* c13 */> f;
  int[] a = {
      /* one */
    1, 2 /* two */
  };
  int[] a = {
    1, /* one */ 2, /* two */
  };
  int[] a = new int[ /* z */3];
  int[] a = new int /* y */[ /* z */3 /* x */];
  int x =
      aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa /* op */
          + /* o2 */ bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* o3 */
          + /* o4 */ ccccccc;
  int xddddddddddddddddddddddddddddddddddddddd = /* o2 */
      bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbccccccccccccccccccccc(cccccccccccc);

  void a(/* p1 */ int a /* p2 */, /* p3 */ int b /* p4 */) /* p5 */ {}

  void a(
      /* p1 */ int aaaaaaaaaaaaaaaaaaaaaaaaaaaaa /* p2 */, /* p3 */
      int bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* p4 */) /* p5 */ {}

  void a() /* t1 */ throws /* t2 */ E /* t3 */, /* t4 */ F /* t5 */ {
    /* t6 */
  } /* t7 */

  void b() {
    return /* r */ 1;
  }

  void b() {
    a(); /* r */
    b(); /* r2 */
    c();
  }

  void b() {
    /* a */
    /* b */
    a();
  }

  void b() {
    /* a */
    /* b */
    a(); /* c */
  }

  void b() {
    /* a */

    a(); /* c */
  }

  void b() {
    if (x /* b */) /* c */ {
    } /* d */ else /* e */ {
      /* f */
    }
    for (/* a */ int i /* b */ = 0; /* c */ i < 2; /* d */ i++ /* e */) /* f */ {}
    for (/* a */ A b /* b */ : /* c */ c /* d */) {}
    x = (/* a */ int) /* b */ y;
    x = x -> /* a */ y;
    x =
        a -> /* a */ {
          b();
        };
    x = a /* a */ -> b;
    x = a /* a */ ? /* b */ c /* d */ : /* e */ f;
    /* aa */ foo();
    try /* z */ {
    } /* a */ catch /* b */ (/* c */ E /* d */ e /* f */) /* g */ {
    }
    switch (a) {
      /* a */
      case /* b */ 1 /* c */: /* d */
        a();
      case /* b */ 1 /* c */: /* d */
        a();
      default: /* e */
        b();
    }
    switch (a) {
      case /* b */ 1 /* c */ -> /* d */ a();
      default /* a */ -> /* b */ {}
    }
    foo().bar(/* a */ ).baz(/* b */ 1) /* c */.foo(/* d */ );
    new /* a */ Foo /* b */(/* c */ ) /* d */ {
      /* e */
    };
    foo(); // a
    foo(
        a, /* a */ // b
        b);
    foo(
        a /* a */, // b
        b);
  }
}

/* before */ class A /* a */ extends /* b */ B /* c */ implements /* d */ C /* e */ {
  /* f */
}

enum E {
  /* a */
  A /* b */, /* c */
  B /* d */; /* e */
  int x;
}

enum E {
  A,
  B, /* c */
}

enum E {
  A,
  B /* c */
}
