package a.b;

class IndentParens {
    @Ann(
        a = 1,
        b = 2
    )
    int f;

    @Ann(
        a = 1
    )
    void m0() {
        @Ann(
            a = 1
        )
        int v;
    }

    int m1() {
        foo(1, bar(
            2
        ));
        a.b(x -> c.d(y ->
            z(y)
        ));
        foo(x ->
            bar(x)
        );
        int v = foo(bar(
            1
        ));
        v = foo(
            1
        );
        if (foo(
            1
        )) {
            x();
        }
        return foo(
            1
        );
    }

    Object m2() {
        return new Foo(
            1
        );
    }

    Object m3() {
        return a.b(
            1
        ).c();
    }

    Object m4() {
        return a.b()
            .c(
                1
            );
    }

    void m5() {
        throw new Foo(
            1
        );
    }

    void m6() {
        foo(
            1
        ).bar();
        foo(new Foo(
            1
        ));
        foo(a, b(
            1
        ), c);
        assertTrue(assertThrows(E.class, () ->
            invoke(new Foo("x"))
        ).getMessage().contains("y"));
        new Runner() {
            void run() {
            }
        }.run(1);
        new Runner() {
            int f;
        };
    }

    Object[] m7() {
        Object[] a = {
            foo(1),
            new Foo(),
            x,
        };
        return new Object[] {
            foo(1),
            x
        };
    }
}
