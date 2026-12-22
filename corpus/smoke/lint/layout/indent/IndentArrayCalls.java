class IndentArrayCalls {
    void m() {
        foo(X.class, () -> {
                a();
            }
        );
        foo(X.class, () -> {
                a();
            });
        foo(X.class, () -> {
            a();
            }
        );
        foo(X.class, () -> {
            a();
        }
        );
        a.b().c(e -> {
                a();
            }
        );
        a.b().c(e -> {
                a();
            });
        foo(X.class, () -> {
                    a();
                }
        );
        foo(X.class, () -> {
              a();
          }
        );
    }
}
