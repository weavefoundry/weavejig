class IndentArrayRunOns {
    @Target(METHOD)
    @Retention(RUNTIME)
    private @interface E {
        int a();
        @Deprecated
        int b() default 1;
    }

    @Target(
        METHOD)
    @interface F {
    }

    void m() {
        String[] r = new String[] {
            "a" + b +
                "c" +
                d,
            e + f(
                g) +
                h,
            i ? j
                : k,
            l.m()
                .n(),
            (o
                + p),
        };
        String[] s = {
            "a" +
                b,
            c
        };
        foo(new String[] {
            "a" +
                b,
            c
        });
        events.assertX( //
            a(), //
            b() //
        );
        events.a().assertX(
            a()
        );
        assertX(
            a()
        );
    }

    String[] t = {
        "a" +
            b,
        c
    };

    @A({
        "a" +
            "b",
        "c"
    })
    void n() {
    }
}
