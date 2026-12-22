class IndentStatementsAfterComments {
    int m(int x) {
        /* a */ int y = 0;
        /* a */ x++;
        for (;;) {
            /* a */ break;
        }
        for (;;) {
            /* a */ continue;
        }
        if (x > 0) {
            /* a */ throw new RuntimeException();
        }
        y = switch (x) {
            case 1:
                /* a */ yield 1;
            default:
                /* a */ yield 2;
        };
        if (x > 1)
            /* a */ x++;
        /* a */ foo(
            x);
        /* a */ new IndentStatementsAfterComments().m(1);
        Runnable r = () -> {
            /* a */ foo(1);
        };
        switch (x) {
            case 1:
                /* a */ foo(1);
                /* a */ break;
            default:
        }
        /* a */ return y;
    }
}
