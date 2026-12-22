class IndentNestedLambdas {
    Object a() {
        return adminCall(
                () -> {
                    try {
                        x();
                    } catch (E e) {
                        if (a) {
                            log.info(
                                    "a"
                                            + "b"
                            );
                        }
                    }
                    foo(
                            a,
                            b
                    );
                }
        );
    }

    void b() {
        s.group(e)
                .childHandler(new C<S>() {
                    @Override
                    public void i(S ch) throws Exception {
                        ch.pipeline()
                                .addLast(e,
                                        new A(),
                                        new B(x)
                                );
                    }
                });
    }

    void c() {
        if (a)
            v = 1 +
        2;
        if (a)
            return p +
        2;
        while (a)
            foo(p,
        t);
        if (a)
            a.b(p,
        t);
        else
            foo(
        t);
    }

    Object d() {
        return inLock(lock, () -> {
            long now = t.m();
            List<L> d = logs.e().stream()
                    .filter(e -> e.g() &&
                            !i.c(e)
                    )
                    .map(e -> {
                                // c
                                T tp = e.k();
                                try {
                                    x();
                                } catch (Throwable e) {
                                    y();
                                }
                            }
                    )
                    .toList();
        });
    }

    void e(int k) {
        switch (k) {
            case 1: {
                x();
            }
            return;
            case 2: {
                x();
            }
            y = 1;
            continue;
            case 3: {
                x();
            }
            if (a) {
                x();
            }
            int v = 1;
            throw e;
            case 4:
                x();
            {
                x();
            }
            break;
            default:
                x();
        }
    }

    void j1() {
        b.table(
                "i"
        ).filter(x)
        .suppress(y)
        .more(z);
    }

    void j2() {
        b.table("i")
        .filter(x)
        .suppress(y);
    }

    void j3() {
        b.table("i").filter(
                x
        )
        .suppress(y)
        .more(z);
    }

    void j4() {
        b.table("i"
        ).filter(x)
        .suppress(y);
    }

    void j5() {
        b.table(
                "i").filter(x)
        .suppress(y);
    }

    Object j6() {
        int v = b.table(
                "i"
        ).filter(x)
        .suppress(y);
        return b.table(
                "i"
        ).filter(x)
        .suppress(y);
    }

    void l() {
        ch.pipeline()
            .addLast(e,
                new A(),
                new B(x)
            );
        when(m.g(
            any()
        )).thenReturn(
            null
        );
    }
}
