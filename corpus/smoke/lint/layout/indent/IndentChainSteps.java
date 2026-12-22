class IndentChainSteps {
    void m0() {
        a.b()
            .c().d()
            .e();
    }

    void m1() {
        a.b().c()
            .d()
            .e();
    }

    void m2() {
        a.b()
            .c()
            .d().e();
    }

    void m3() {
        a.b(1).c(2)
            .d(3);
    }

    void m4() {
        a.b()
            .c(1,
                2);
    }

    void m5() {
        a.b()
            .c(
                1
            );
    }

    void m6() {
        foo()
            .bar();
    }

    void m7() {
        foo().bar()
            .baz();
    }

    void m8() {
        this.a.b()
            .c();
    }

    void m9() {
        a.b.c()
            .d();
    }

    void m10() {
        a
            .b
            .c();
    }

    void m11() {
        new Foo()
            .a()
            .b();
    }

    void m12() {
        Foo.<T>a()
            .b();
    }

    void m13() {
        super.a()
            .b();
    }

    void m14() {
        ((Foo) a).b()
            .c();
    }

    void m15() {
        a.b().c().d()
            .e();
    }

    void m16() {
        a.b()
            .c()
            .d()
            .e()
            .f();
    }

    void m17() {
        a.b(x)
            .c(y).d(z)
            .e(w)
            .f(v);
    }

    void m18() {
        a.b().
            c().
            d();
    }

    void m19() {
        a.b(c.d()
            .e());
    }

    void m20() {
        a.b(c.d()
            .e())
            .f();
    }

    void m21() {
        foo(a.b()
            .c(),
            d);
    }

    void m22() {
        a.b()
            .c()
            .d(e.f()
                .g());
    }

    void m23() {
        x = a.b()
            .c()
            .d();
    }

    void m24() {
        a.b()
            .c()[0]
            .d();
    }

    void m25() {
        a.b()
            .c
            .d();
    }

    void m26() {
        a.b()
            .c().d
            .e();
    }

    void m27() {
        a().b()
            .c();
    }

    void m28() {
        a(1).b(2)
            .c(3)
            .d(4);
    }

    void m29() {
        a()
            .b();
    }

    void m30() {
        a.b()
            .c(1)
            .d(2,
                3)
            .e();
    }

    void m31() {
        a.b()
            .c(
                1)
            .d();
    }

    void m32() {
        a.b(
            1)
            .c();
    }

    void m33() {
        a.b(
            1).c();
    }

    void m34() {
        a.b(1,
            2).c().d();
    }

}
