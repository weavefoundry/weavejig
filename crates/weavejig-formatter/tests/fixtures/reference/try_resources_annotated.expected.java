class A {
  void f() {
    try (@A @B Connection con = reporting.getConnection();
        A a = b) {
      f();
    }
    try (@A(1)
            @B
            Connection con = reporting.getConnection();
        A a = b) {
      f();
    }
    try (@A(1)
        @B
        Connection con = reporting.getConnection()) {
      f();
    }
    try (@A(1)
        final Connection con = reporting.getConnection()) {
      f();
    }
    try (@A final Connection con = reporting.getConnection()) {
      f();
    }
    try (final @A Connection con = reporting.getConnection()) {
      f();
    }
    try (@A @B final Connection con = reporting.getConnection();
        A a = b) {
      f();
    }
    try (@A(1)
            final Connection con = reporting.getConnection();
        A a = b) {
      f();
    }
    try (@A(1)
        Connection con =
            reporting.getConnectionnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn(
                aaaaaaaaaaaaaaa)) {
      f();
    }
    try ( // foo
    A a = b) {
      f();
    }
    try (/* foo */ A a = b) {
      f();
    }
    try (
        /* foo */ A a = b;
        B b = c /* x */) {
      f();
    }
    try (A a = b;
        // foo
        B b = c;
        // bar
        ) {
      f();
    }
    try (A a = b;
        B b = c) {
      f();
    }
    try (a.b.c;
        d.e) {
      f();
    }
    try (Foo foo =
        bar.baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz()
            .baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz()
            .baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz()) {
      f();
    }
    try (Foo foo =
            bar.baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz()
                .baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz()
                .baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz();
        A a = b) {
      f();
    }
  }
}
