class IndentMixed {
    Object m() {
        return Arrays.asList(new Object[][] {
            {A.b,
                c, "d",
                e},
            {
                f,
                g
            },
          {A.b,
              c,
              e },
        });
    }

    Object n() {
        for (F f :
            new F[] {a, b}) {
            x();
        }
        for (F f :
            g()) {
            x();
        }
        for (int i = 0;
            i < new F[] {a}.length;
            i++) {
            x();
        }
        S s = cst(new F[]{
            csf("id"),
            b,
            csf("c")
                .d()
        });
        cst(new F[]{
            csf("id"),
            b
        });
        return A.dc(
            a, b);
    }

    Object o() {
        return dc(
            a, b);
    }

    Object p() {
        return a.b.dc(
            a, b);
    }

    Object q() {
        return this.dc(
            a, b);
    }

    Object r() {
        return a().dc(
            a, b);
    }

    Object s() {
        x = A.dc(
            a, b);
        A.dc(
            a, b);
        throw A.dc(
            a, b);
    }

    A.B t() {
        return null;
    }

    a.b.C u;

    A.B<C> v() {
        return null;
    }

    A.B[] w() {
        return null;
    }
}
