class IndentChainLambdaBodies {
    void c2() {
        List<X> l = logs.e().stream()
                .filter(e)
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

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

    Object d2() {
        Runnable r = () -> {
            List<X> l = logs.e().stream()
                    .filter(e)
                    .map(e -> {
                                X t = e.k();
                            }
                    )
                    .toList();
        };
    }

    Object d3() {
        if (a) {
            List<X> l = logs.e().stream()
                    .filter(e)
                    .map(e -> {
                                X t = e.k();
                            }
                    )
                    .toList();
        }
    }
}
