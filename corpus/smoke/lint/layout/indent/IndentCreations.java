class IndentCreations {
    void m() {
        Foo f =
            new Foo(
                a,
                b.c,
                d());
        f = new Foo(
            a,
            b);
        return new Foo(
            a,
            b);
    }

    void n() {
        Foo g =
            new Foo(
                a,
                new Bar(
                    x,
                    y),
                b);
        call(
            new Foo(
                a,
                b));
        Foo h = new Foo(
            a,
            b) {
            int x;
        };
        try (Foo r = new Foo(
                a);
            Bar s =
                new Bar(
                    a,
                    b)) {
            x();
        }
        f =
            new Foo(
                a,
                b);
        return
            new Foo(
                a,
                b);
    }

    Foo f =
        new Foo(
            a,
            b);
}
