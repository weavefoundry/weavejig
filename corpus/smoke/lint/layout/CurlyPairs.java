class CurlyPairs {
    int m(int x, boolean c) {
        int y =switch (x) { default -> 1; };
        y = foo(switch(x) { default -> 1; });
        java.util.function.IntSupplier s = () ->switch (x) { default -> 1; };
        y = c ?switch (x) { default -> 1; } :switch (x) { default -> 2; };
        y = (int)switch (x) { default -> 1; };
        y = -switch (x) { default -> 1; };
        y +=switch (x) { default -> 1; };
        if (c)switch (x) { default -> x++; }
        y = foo((switch (x) { default -> 1; }));
        y = foo(c ? 1 :switch (x) { default -> 1; });
        return y;
    }
    void n(int x) {
        if (x > 0) {
            x++; }
        if (x > 0) {
            if (x > 1) {
                x++;
            } }
        while (x > 0) {
            { x++; } }
        while (x > 0) {
            { x++;
            }}
        if (x > 0) { x++;
        }
        try {
            x++;
        } finally { {
            x--;
        }}
        Runnable r = () -> {
            {
                n(1);
            }};
        for (;;) {{
            break;
        }} n(1);
    }
    class D {
        void o() {
        }}
    class E {{
        n(1);
    }}
}
