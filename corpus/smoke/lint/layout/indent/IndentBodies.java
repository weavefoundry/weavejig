package a.b;

class IndentBodies {
    private static final Ticker T =
        new Ticker() {
            public long read() {
                return 1;
            }
        };

    Runnable r =
        () -> {
            x();
        };

    IndentBodies() {
        super(
            1,
            2);
    }

    IndentBodies(int a) {
        this(
            1,
            2
        );
        x();
    }

    IndentBodies(
        int a,
        int b
    ) throws Exception {
        super(a);
    }

    void m1(
        int a,
        int b
    ) {
        Ticker t =
            new Ticker() {
                public long read() {
                    return 1;
                }
            };
        foo(
            new Ticker() {
                public long read() {
                    return 1;
                }
            });
        return
            new Ticker() {
                int f;
            };
    }

    void m2() {
        t =
            new Ticker() {
                int f;
            };
        Runnable r =
            () -> {
                x();
            };
        r =
            () -> {
                x();
            };
        Object o = foo(1,
            new Ticker() {
                int f;
            });
    }

    @Deprecated
    @SuppressWarnings("x")
    class C1 {
    }

    @Deprecated
    public
    class C2 {
    }

    @Deprecated
    interface I1 {
    }

    @Deprecated
    enum E1 {
        A
    }

    @Deprecated
    record R1(
        int a,
        int b
    ) {
    }

    class C3<
        T
    > extends Object {
    }

    <T> void m3(
        T a
    ) throws
        Exception {
    }

    void m4() {
        try (
            A a = b();
            C c = d()
        ) {
            x();
        }
        for (
            int i = 0;
            i < 1;
            i++
        ) {
            x();
        }
        while (
            x
        ) {
            y();
        }
        switch (
            x
        ) {
            default:
        }
        synchronized (
            x
        ) {
            y();
        }
        new Foo(
            1
        );
        Foo f = new Foo(
            1
        );
        try {
            x();
        } catch (
            Exception e
        ) {
            y();
        }
    }
}
