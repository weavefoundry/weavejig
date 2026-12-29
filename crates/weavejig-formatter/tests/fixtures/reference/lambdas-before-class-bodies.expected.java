class A {
  void f() {
    try {
      a();
    } catch (@SuppressWarnings("unused") IndexOutOfBoundsException | IllegalArgumentException e1) {
      a();
    }
    try {
      a();
    } catch (@SuppressWarnings("unused") A | B e1) {
      a();
    }
    try {
      a();
    } catch (@Foo A | B e1) {
      a();
    }
    try {
      a();
    } catch (final @Foo A | B e1) {
      a();
    }
    try {
      a();
    } catch (@Foo final A | B e1) {
      a();
    }
    try {
      a();
    } catch (@Foo("a") final A | B e1) {
      a();
    }
    try {
      a();
    } catch (@Foo
        IndexOutOfBoundsExceptionnnnnnnnnnnnnnnnnnnnnnnn
        | IllegalArgumentExceptionnnnnnnnnnnnnnnnn e1) {
      a();
    }
    try {
      a();
    } catch (@Foo A | B e1) {
      a();
    }
    try {
      a();
    } catch (
        @Foo("a")
        A e1) {
      a();
    }
    return new FutureTask<>(
        () -> {
          a();
        }) {
      void b() {}
    };
  }

  void g() {
    return new FutureTask<>(() -> {
      a();
    });
    FutureTask x =
        new FutureTask<>(
            () -> {
              a();
            }) {
          void b() {}
        };
    x =
        new FutureTask<>(
            () -> {
              a();
            }) {
          void b() {}
        };
    f(
        new FutureTask<>(
            () -> {
              a();
            }) {
          void b() {}
        });
    new FutureTask<>(
        () -> {
          a();
        }) {
      void b() {}
    };
    new FutureTask<>(
        () -> {
          a();
        }) {};
    new FutureTask<>(() -> a()) {
      void b() {}
    };
    new FutureTask<>(
        a,
        () -> {
          a();
        }) {
      void b() {}
    };
    return new CFFDataReader().new CFFIndexData() {
      void b() {}
    };
    a =
        cffReader.new CFFIndexData() {
          void b() {}
        };
    A a =
        cffReader.new CFFIndexData() {
          void b() {}
        };
    f(
        cffReader.new CFFIndexData() {
          void b() {}
        });
    f(cffReader.new CFFIndexData());
    f(
        new CFFDataReader().new CFFIndexData() {
          void b() {}
        });
    cffReader.new CFFIndexData() {
      void b() {}
    };
    cffReader.new CFFIndexData() {
      void b() {}
    }.foo();
    A aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa =
        cffReaderrrrrrrrrr.new CFFIndexData(bbbbbbbbbbbb);
    a.b().cffReader.new CFFIndexData() {
      void b() {}
    };
  }
}
