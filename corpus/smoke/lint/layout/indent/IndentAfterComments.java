class IndentAfterComments {
    /* a */ int e;
    /** doc */ int f;
/* aaa */ int g;
    void m(int x) {
        /* x */ foo();
/* xxxxxx */ foo();
/* x */ foo();
        /* x */ if (x > 0) {
            x++;
        /* y */ }
        int y = x
            /* z */ + 1;
        foo(
            /* arg */ x);
        /* a */ /* b */ foo();
    /* a */ /* b */ foo();
    }
    /* m */ void n() {
    }
/* c */ }
