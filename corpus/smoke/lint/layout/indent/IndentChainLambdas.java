class IndentChainLambdas {
    void c1() {
        List<X> l = logs.stream()
              .filter(e)
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

    void c2() {
        List<X> l = logs.e().stream()
              .filter(e)
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

    void c3() {
        List<X> l = logs.e().f().stream()
              .filter(e)
                  .other(e)
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

    void c4() {
        List<X> l = logs.e().stream()
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

    void c5() {
        logs.e().stream()
              .filter(e)
                .map(e -> {
                            X t = e.k();
                        }
                )
                .toList();
    }

    void c6() {
        List<X> l = logs.e().stream()
              .filter(e)
                .map(e -> {
                            X t = e.k();
                        });
        l = logs.e().stream()
              .filter(e)
                .map(e -> {
                            X t = e.k();
                        }
                );
    }

    void n() {
        foo(e,
                  new A(),
                  new B(x)
        );
        ch.pipeline()
                .addLast(
                          new A(),
                          new B(x)
                );
        ch.addLast(
                  new A(),
                  new B(x));
        ch.pipeline()
                .addLast(e,
                          new A(),
                          new B(x));
        ch.pipeline().addLast(e,
                          new A(),
                          new B(x));
    }

    void s() {
        a.b()
            .c(
                x
            );
        a.b(
            y
        ).c(
            x
        );
        a.b(y)
            .c(z).d(
                x
            );
    }
}
