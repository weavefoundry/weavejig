class IndentCallStarts {
  void m() {
    Foo f1 =
        new Foo(
            a,
            d() + 1,
            b.c() ? e : f,
            g[0] + 1,
            1 + d(),
            h
                + d(),
            i +
            d(),
            j);
    Object[] k = {
      a,
      d() + 1,
      b.c() ? e : f,
      g[0] + 1,
      1 + d(),
      (x -> y),
      d()
    };
  }
}
