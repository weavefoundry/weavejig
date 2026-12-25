class A {
  void f() {
    f(
        aaa, bbb,
        ccc, ddd);
    f(
        aaa, bbb++,
        ccc, ddd);
    f(
        aaa, bbb,
        ccc, ddd++);
    x += f(aaa, bbb, ccc, ddd);
    x =
        f(
            aaa, bbb,
            ccc, ddd);
    x += y.f(aaa, bbb, ccc, ddd);
    y.f(
        aaa, bbb,
        ccc, ddd);
    y.f(
        AAA, bbb++,
        ccc, ddd);
    f(
        aaa, bbb,
        ccc, ddd,
        eee, fff);
    f(
        aaa, b.c(),
        ccc, d.e());
    f(aaa, b.c(), ccc, 1);
    f(aaa, b.c(), ccc, 1, ddd, "a");
    f(
        "a", 1,
        "b", 2);
    f("a", 1, "b", c);
    f(
        1, 2,
        3, 4);
    f(1, 2, 3, a);
    f(1, 2, a, 3);
    f(a, 2, 3, a);
    x =
        f(
            "aaa", bbb,
            "ccc", ddd);
    f(a, 1, b, c, d, "e", f, x());
    f(a, 1, b, 2, d, "e", f, x());
    f(
        a, 1,
        b, 2,
        d, 3,
        f, x());
    f(
        a, 1,
        b, 2,
        d, "e",
        f, x(),
        g, 4);
    f(
        A.B, C.D,
        E.F, G.H);
    f(aaa, bbb, c, ccc, ddd, d);
    f(aaa, bbb, 1, 2, ccc, ddd, 3, 4);
  }
}
