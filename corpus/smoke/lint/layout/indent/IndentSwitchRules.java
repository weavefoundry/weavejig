class IndentSwitchRules {
    Object m(int b) {
        return switch (b) {
            case 1 -> new T() {
                @Override
                boolean a() {
                    return true;
                }
            };
            case 2 -> w.s(
                    a,
                    b
            );
            case 3 -> w.s(
                a,
                b);
            case 4 ->
                    throw new E("x");
            case 5 ->
                new T() {
                    int x;
                };
            default -> {
                yield 1;
            }
        };
    }

    void n(int b) {
        switch (b) {
            case 1 -> new T() {
                int x;
            }.run();
            case 2 -> w.s(
                    a,
                    b
            );
            default ->
                    throw new E("x");
        }
        f(
            new A.B<C>()
                .put(1)
                .put(2));
        f(
            new A()
                .put(1));
    }
}
