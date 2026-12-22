class IndentArrayElements {
    void m() {
        Object[] a = {
                foo(1),
                "y".bar(),
                new Foo(),
                x,
                a.b,
                a + b,
                (x),
                x -> y,
                foo(1)
                    .bar(),
                x[1],
                (int) y,
                -x,
                A::b,
                a ? b : c,
                foo(
                    1),
        };
        Object[] b = {
          foo(1),
          "y".bar(),
          new Foo(),
        };
        Object[] c = {
            foo(1),
            "y".bar(),
            new Foo(),
            new Foo(
                1),
            new Foo() {
                int f;
            },
            foo(1)
                .bar(),
            foo(1)
            .bar(),
            foo(
            1),
            x -> {
                y();
            },
        };
    }
}
