class IndentLambdaCreations {
    void m() {
        return new Splitter(
            (splitter, toSplit) ->
                new SplittingIterator(splitter, toSplit) {
                    @Override
                    int a() {
                        return 1;
                    }
                });
    }

    void n() {
        assertFailure(
            Runnable.class,
            runnable ->
                new ForwardingRunnable(runnable) {
                    public String toString() {
                        return "";
                    }
                },
            "toString()");
        F f = x ->
            new G(x) {
                int a;
            };
        g(x ->
            new G(x) {
                int a;
            });
        new T<Integer>(
            5,
            A.b,
            c(),
            D.e) {
            int a;
        }.test();
        new T(
            5,
            b).test();
        t =
            new N(
                "a"
                    + b
                    + c);
        new U(
            5,
            b);
    }
}
