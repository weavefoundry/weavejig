class A {
  void g(
      Class<
              Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
              Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              Ccccccccccccccc>[]
          initializers) {
    Class<
            Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            Ccccccccccccccc>[]
        initializers;
    x =
        (Class<
                    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                    Ccccccccccccccc>
                [])
            y;
    x =
        y
            instanceof
            Class<
                    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                    Ccccccccccccccc>
                [];
    x =
        y
            instanceof
            Class<
                        Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                        Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                        Ccccccccccccccc>
                    []
                z;
    for (Class<
            Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            Ccccccccccccccc>[]
        z : a) {}
    for (Class<
                Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                Ccccccccccccccc>[]
            z = a;
        ; ) {}
    try (Class<
                Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                Ccccccccccccccc>
            []
        z = a) {}
    x =
        Class<
                    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                    Ccccccccccccccc>
                []
            ::new;
    f(
        (Class<
                    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                    Ccccccccccccccc>[]
                a) -> b);
    x =
        new Class<
                Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                Ccccccccccccccc>[] {};
  }

  void g(
      Class<
              Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
              Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              Ccccccccccccccc>...
          initializers) {}

  void g(
      Class<Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb>
              ...
          initializers) {}

  void g(
      Class<Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb>...
          initializers) {}

  void g(
      Class<Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb>[]
              ...
          initializers) {}

  void g(
      Class<Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, C>
              []...
          initializers) {}

  void g(
      Class<
              Class<
                  Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                  Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb>>...
          initializers) {}

  record R(
      Class<
              Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
              Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              Ccccccccccccccc>[]
          a) {}
}
