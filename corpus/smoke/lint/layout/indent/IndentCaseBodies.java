class IndentCaseBodies {
    int a(int k) {
        return switch (k) {
            case 1 -> new Foo(
                a,
                new Bar(b),
                c
            );
            case 2 -> foo(
                a,
                b
            );
            default -> new Foo(a,
                b);
        };
    }

    void b(int k) {
        switch (k) {
            case 1: {
                x();
            }
            break;
            case 2: {
                x();
            }
            x();
            break;
            default:
                x();
        }
    }

    void c() {
        List<X> l = logs.stream()
                .filter(e -> e.a() &&
                        e.b()
                )
                .map(e -> {
                            // c
                            X t = e.k();
                            try {
                                x();
                            } catch (E e) {
                                y();
                            }
                            return t;
                        }
                )
                .toList();
    }

    void d() {
        Foo f = new Foo(
            new Bar("foo", 0), () -> {
            x();
            return y();
        },
            b);
        Foo g = new Foo(a, b,
                c, t -> o(m), (p, q) -> {
        }, s, m) {
            int x;
        };
    }

    void e() {
        if (a)
            foo(p,
        "s" + t);
        if (a)
            foo(p,
        t);
        foo(p,
    "s" + t);
    }

    void g() {
        log.info(
                "a"
                        + "b" + C + "c"
            );
        write(
                "a" + c + "b",
                () -> x.y(c)
            );
        check(
                r.m().c("R" + e),
                "M" + r.m() + "x"
            );
        foo(
                a,
                b
            );
    }

    void h() {
        when(m.g(
            any(),
            eq(false)
        )).thenReturn(
            null
        );
    }

    void j() {
        b.table(
                "i",
                M.as(S.p("s", D))
        ).filter((k, v) -> true)
        .suppress(S.u(D, S.B.u()));
    }

    void k() {
        int s = 1 +
                2 + p // c
            ;
        ch.pipeline()
                .addLast(e,
                        new A(),
                        new B(x)
                );
    }
}
