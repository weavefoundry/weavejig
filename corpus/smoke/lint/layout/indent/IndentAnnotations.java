package a.b;

class IndentAnnotations {
    @SuppressWarnings(
        "x")
    int f1;

    @SuppressWarnings(
        "x")
    void m1() {
        @SuppressWarnings(
            "x")
        int v = 1;
    }

    @SuppressWarnings({
        "x",
        "y"
    })
    void m2() {
        foo(1,
            2, x -> {
                y();
            });
        foo(1,
            2, new Object() {
                int f;
            });
    }

    void m3() {
        outer:
        if (x) {
            y();
        } else {
            z();
        }
        inner:
        while (x) {
            y();
        }
        block:
        {
            y();
        }
        sw:
        switch (x) {
            case 1:
                y();
                break;
            default:
        }
    }

    void m4() {
        if (
            x
        ) {
            y();
        }
        int v = foo(
            1
        );
        a.b().c(
            1
        );
        a.b().c().d
            .e();
        a.b()
            .c().d.e
            .f();
    }

    int m5() {
        y = switch (x) {
            case 1 ->
                2;
            default ->
                3;
        };
        return switch (x) {
            case 1 ->
                2;
            default ->
                3;
        };
    }

    void m6() {
        Runnable r = () -> {
            x();
        };
        list.stream()
            .map(x -> {
                return x;
            })
            .forEach(
                x -> {
                    y();
                });
        foo(() -> {
            x();
        }, () -> {
            y();
        });
        return foo(1,
            x -> {
                y();
            });
    }

    void m7()
    {
        if (x)
        {
            y();
        }
        lab:
        for (;;)
        {
            y();
        }
        Runnable r = () ->
        {
            x();
        };
        foo(new Object()
        {
            int f;
        });
    }

    void m8() {
        x = cond
            ? foo(1,
                2)
            : bar(
                3);
        String s = "a"
            + "b"
            + foo(
                1);
        foo(a
            + b,
            c);
        foo(bar(
            1),
            2);
    }
}
