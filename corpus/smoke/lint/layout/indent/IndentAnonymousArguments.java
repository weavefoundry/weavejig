class IndentAnonymousArguments extends B {
    IndentAnonymousArguments(int config) {
        super("name",
                new R(
                        a,
                        b
                ) {
                    @Override
                    public int f() {
                        return 1;
                    }
                },
                config
        );
    }

    void m() {
        foo("name",
                new R(
                        a,
                        b
                ) {
                    @Override
                    public int f() {
                        return 1;
                    }
                },
                config
        );
        foo("name",
                new R(a, b) {
                    @Override
                    public int f() {
                        return 1;
                    }
                },
                config
        );
        foo(
                new R(a, b) {
                    @Override
                    public int f() {
                        return 1;
                    }
                }
        );
        x.foo(1).bar("name",
                new R(a, b) {
                    @Override
                    public int f() {
                        return 1;
                    }
                }
        );
    }
}
