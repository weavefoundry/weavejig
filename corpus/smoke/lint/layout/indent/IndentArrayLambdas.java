class IndentArrayLambdas {
    void m() {
        Object[] c = {
            foo(1),
            x -> {
                y();
            },
            (a, b) -> {
                y();
            }
        };
        F f =
            x -> {
                y();
            };
        return x -> {
            y();
        };
    }

    F g = new F[] {
        x -> {
            y();
        },
    };
}
