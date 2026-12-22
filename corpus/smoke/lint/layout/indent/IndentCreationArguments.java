class IndentCreationArguments {
  void m() {
    Foo f1 =
        new Foo(
            d(),
            a,
            b);
    Foo f2 =
        new Foo(
            a,
            d(),
            b);
    Foo f3 =
        new Foo(
            a.b(),
            c,
            new Bar(
                d(),
                e,
                f),
            g);
    Foo f4 =
        new Foo(
            a.b,
            x -> y,
            c,
            (int) d,
            e + f,
            "s",
            g);
    Foo f5 =
        new Foo(
            "s",
            a,
            b[0],
            c);
    Foo f6 =
        new Foo(
            a, d(),
            b,
            d(), c,
            e);
    Foo f7 =
        new Foo(
            1 + d(),
            b,
            c);
    Foo f8 =
        new Foo(
            a ->
                b,
            c);
  }
}
