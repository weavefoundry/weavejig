class SwitchArguments {
    enum A { X, Y,; }
    enum B { X, Y,}
    enum C { X,Y }
    enum D { X, Y,;int f; }
    int m(int x) {
        int y = foo(switch (x) { default -> 1; });
        y = (switch (x) { default -> 1; });
        y = foo(1,switch (x) { default -> 1; });
        y = 1+switch (x) { default -> 1; };
        y =switch (x) { default -> 1; };
        int[] a = {switch (x) { default -> 1; }};
        return(switch (x) { default -> 1; });
    }
    void n(int x) {
        if (x > 0) {{
            x++;
        }}
        if (x > 0) {{
            x++;
        }
        }
        if (x > 0) { {
            x++;
        } }
    }
}
