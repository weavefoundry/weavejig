class IndentChains {
    void chains() {
        a.b()
            .c()
            .d()
            .e();
        a.b(1,
            2)
            .c(3,
                4)
            .d();
        a
            .b()
            .c();
        a.b().c()
            .d().e()
            .f();
        Object v = a.b()
            .c()
            .d();
        Object w = a.b(1,
            2)
            .c(3,
                4);
        return a.b()
            .c()
            .d();
    }

    void calls() {
        foo(bar(1,
            2),
            3);
        foo(1, bar(2,
            3));
        foo(
            bar(
                1),
            2);
        foo(a
            + b,
            c);
        foo(a,
            b
                + c);
        this.x = foo(1,
            2);
        x = y
            + z;
        x =
            y;
        Object o = foo(1,
            2);
        Object p = foo(
            1,
            2
        );
        return foo(1,
            2);
    }

    void misc() {
        throw new X(
            "a",
            b);
    }

    void misc2() {
        new Foo(
            1,
            2);
        new Foo(1,
            2).bar();
        return new Foo(
            1,
            2);
    }

    void misc3() {
        return a
            + b;
    }

    void misc4() {
        return cond
            ? a
            : b;
    }

    void misc5() {
        assert a
            : "m";
        x[1
            + 2] = 3;
        int q = x[1
            + 2];
        y = (Foo)
            z;
        if (foo(1,
            2)) {
            return;
        }
        while (a
            && foo(1,
                2)) {
            x++;
        }
        for (Foo f : foo(1,
            2)) {
            x++;
        }
    }

    void lambdas() {
        foo(x -> x
            + 1);
        foo(x ->
            x + 1);
        foo(1, x -> {
            y();
        }).bar(z -> {
            w();
        });
        a.b(x -> {
            y();
        })
            .c(z -> {
                w();
            });
        Object o = a.b(x -> {
            y();
        });
        return a.b(x -> {
            y();
        });
    }

    void lambdas2() {
        a.b()
            .c(new Runnable() {
                public void run() {
                    x();
                }
            })
            .d();
        foo(1, new Object() {
            int f;
        }, x -> {
            y();
        });
        Runnable r = cond
            ? () -> {
                x();
            }
            : null;
        Function f = a -> b -> {
            x();
        };
        list.forEach(
            x -> {
                y();
            });
        foo(new Bar(1,
            2) {
            int f;
        });
    }
}
