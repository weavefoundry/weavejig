class IndentNew {
    void m() {
        Foo a =
            new Foo(
            x,
            Errors.NONE,
            y.z(),
                w);
        Foo b =
          new Foo(
            x,
              y,
                w);
        Foo c =
                new Foo(
            x,
                y,
                    w);
        Foo d = new Foo(
          x,
            y,
                bar(1,
                  2));
        foo(
            new Foo(
            x,
                y),
          new Foo(1),
            new Foo(1));
        foo(1,
          bar(2),
          x.bar(2),
            y);
        return new Foo(
          x,
          y.z(),
            w);
    }
    void n() {
      Foo a =
          new Foo(
              x,
              y);
      foo(
          new Foo(
              x),
          bar(1),
          y);
      try (Foo f =
          bar(1)) {
      }
      try (Foo f =
          new Foo(1);
          Bar b = c) {
      }
    }
    void o() {
        try (Foo f =
          bar(1);
          Bar b =
              c) {
        }
        x = (Foo)
          new Foo(1);
        x = (Foo)
            new Foo(1) {
            };
    }
}
