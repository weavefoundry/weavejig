class IndentCreationArgumentKinds {
  void m() {
    Foo f0 =
        new Foo(
            a,
            zz);
    Foo f1 =
        new Foo(
            "s",
            zz);
    Foo f2 =
        new Foo(
            1,
            zz);
    Foo f3 =
        new Foo(
            -a,
            zz);
    Foo f4 =
        new Foo(
            !a,
            zz);
    Foo f5 =
        new Foo(
            (int) d,
            zz);
    Foo f6 =
        new Foo(
            (a),
            zz);
    Foo f7 =
        new Foo(
            new X(),
            zz);
    Foo f8 =
        new Foo(
            a ? b : c,
            zz);
    Foo f9 =
        new Foo(
            a + b,
            zz);
    Foo f10 =
        new Foo(
            A.class,
            zz);
    Foo f11 =
        new Foo(
            A::b,
            zz);
    Foo f12 =
        new Foo(
            this,
            zz);
    Foo f13 =
        new Foo(
            a[0],
            zz);
    Foo f14 =
        new Foo(
            a.b,
            zz);
    Foo f15 =
        new Foo(
            a.b.c,
            zz);
    Foo f16 =
        new Foo(
            this.a,
            zz);
    Foo f17 =
        new Foo(
            true,
            zz);
    Foo f18 =
        new Foo(
            null,
            zz);
    Foo f19 =
        new Foo(
            'c',
            zz);
    Foo f20 =
        new Foo(
            a++,
            zz);
    Foo f21 =
        new Foo(
            ++a,
            zz);
    Foo f22 =
        new Foo(
            a = b,
            zz);
    Foo f23 =
        new Foo(
            a instanceof B,
            zz);
    Foo f24 =
        new Foo(
            new int[] {1},
            zz);
    Foo f25 =
        new Foo(
            new int[2],
            zz);
    Foo f26 =
        new Foo(
            x -> y,
            zz);
    Foo f27 =
        new Foo(
            (x) -> y,
            zz);
    Foo f28 =
        new Foo(
            () -> y,
            zz);
    Foo f29 =
        new Foo(
            d(),
            zz);
    Foo f30 =
        new Foo(
            a.d(),
            zz);
    Foo f31 =
        new Foo(
            super.d(),
            zz);
    Foo f32 =
        new Foo(
            A.super.d(),
            zz);
    Foo f33 =
        new Foo(
            a.new B(),
            zz);
    Foo f34 =
        new Foo(
            switch (a) { default -> 1; },
            zz);
    Foo f35 =
        new Foo(
            (a, b) -> y,
            zz);
    Foo f36 =
        new Foo(
            (A) -> y,
            zz);
    Foo f37 =
        new Foo(
            int.class,
            zz);
    Foo f38 =
        new Foo(
            a
                + b,
            zz);
    Foo f39 =
        new Foo(
            new X() {},
            zz);
    Foo f40 =
        new Foo(
            new X().d(),
            zz);
    Foo f41 =
        new Foo(
            (a).d(),
            zz);
    Foo f42 =
        new Foo(
            a.<T>d(),
            zz);
    Foo f43 =
        new Foo(
            -1,
            zz);
    Foo f44 =
        new Foo(
            1.0f,
            zz);
    Foo f45 =
        new Foo(
            "s" + a,
            zz);
    Foo f46 =
        new Foo(
            a == b,
            zz);
    Foo f47 =
        new Foo(
            (int) d(),
            zz);
    Foo f48 =
        new Foo(
            ~a,
            zz);
    Foo f49 =
        new Foo(
            A.B.c,
            zz);
    Foo g =
        new Foo(
            a,
            a,
            "s",
            1,
            -a,
            !a,
            (int) d,
            (a),
            new X(),
            a ? b : c,
            a + b,
            A.class,
            A::b,
            this,
            a[0],
            a.b,
            a.b.c,
            this.a,
            true,
            null,
            'c',
            a++,
            ++a,
            a = b,
            a instanceof B,
            new int[] {1},
            new int[2],
            x -> y,
            (x) -> y,
            () -> y,
            d(),
            a.d(),
            super.d(),
            A.super.d(),
            a.new B(),
            switch (a) { default -> 1; },
            (a, b) -> y,
            (A) -> y,
            int.class,
            a
                + b,
            new X() {},
            new X().d(),
            (a).d(),
            a.<T>d(),
            -1,
            1.0f,
            "s" + a,
            a == b,
            (int) d(),
            ~a,
            A.B.c,
            zz);
  }
}
