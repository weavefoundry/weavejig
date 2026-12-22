class IndentLambdasInLambdas {
    Object d() {
        return inLock(lock, () -> {
            List<X> l = logs.e().stream()
                    .filter(e)
                    .map(e -> {
                                X t = e.k();
                            }
                    )
                    .toList();
        });
    }

    void e() {
        inLock(lock, () -> {
            foo(e -> {
                        X t = e.k();
                    }
            );
        });
    }

    void f() {
        inLock(lock, () -> {
            List<X> l = logs.stream().map(e -> {
                        X t = e.k();
                    }
            );
        });
    }

    void g() {
        inLock(() -> {
            run(() -> {
                List<X> l = logs.e().stream()
                        .map(e -> {
                                    X t = e.k();
                                }
                        )
                        .toList();
            });
        });
    }
}
