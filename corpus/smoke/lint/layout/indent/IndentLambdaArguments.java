class IndentLambdaArguments {
    void m() {
        service.schedule(() -> {
                a();
                if (b) {
                    c();
                }
            }, 100L, d
        );
        service.schedule(() -> {
            a();
        }, 100L, d
        );
        service.schedule(() -> {
            a();
        }, 100L, d);
        service.schedule(() -> {
                a();
            },
            100L);
        schedule(() -> {
                a();
            }, 100L,
            d
        );
        x = schedule(() -> {
                a();
            }, 100L
        );
        a.b().schedule(() -> {
                a();
            }, 100L
        );
        schedule(e, () -> {
                a();
            }
        );
    }
}
