class A {
  void m() {
    boolean z =
        x.f(() -> {
          a();
        })
            > 1;
    z =
        x.f(() -> {
          a();
        })
                > 1
            || b;
    g(
        x.f(() -> {
          a();
        })
            > 1);
    g(
        x.f(() -> {
          a();
        })
            > 1,
        b);
    return x.b()
            .f(() -> {
              a();
            })
        > 1;
    return x.b(c)
            .f(() -> {
              a();
            })
            .c()
        > 1;
    return !x.f(() -> {
      a();
    })
        && d;
    return x.f(() -> {
      a();
    })
        ? b
        : c;
    return f(() -> {
      a();
    })
        ? b
        : c;
    return x.f(
            b,
            () -> {
              a();
            })
        ? b
        : c;
    return x.f(
            b,
            () -> {
              a();
            })
        > 1;
    return f(() -> {
      a();
    })
        + new X(() -> {
          a();
        })
        + 1;
    return (f(() -> {
      a();
    })
            + new X(() -> {
              a();
            }))
        * 1;
    return (x.f(() -> {
      a();
    })
            || b)
        && c;
    return (x.f(() -> {
      a();
    }));
    return ((T) x)
            .f(() -> {
              a();
            })
        && c;

    foo[
            f(() -> {
              a();
            })] =
        1;
    f(() -> {
      a();
    })[1] =
        1;
    f(
                () -> {
                  a();
                })
            .x =
        1;
    f(
                () -> {
                  a();
                })
            .x +=
        1;
    if (f(
            () -> {
              a();
            })
        ? b
        : c) {
      return;
    }
    if (x.f(
            () -> {
              a();
            })
        .b()) {
      return;
    }
    if (x.f(
            () -> {
              a();
            })
        .b()
        .c()) {
      return;
    }
    if (((X)
            x.f(() -> {
              a();
            }))
        .b()
        .c()) {
      return;
    }
    if ((X)
        x.f(() -> {
          a();
        })) {
      return;
    }
    if (a(b)[
        x.f(() -> {
          a();
        })]) {
      return;
    }
    if (x.f(
            () -> {
              a();
            })
        instanceof T) {
      return;
    }
    if (f(
        aaaaaaaaaaaaaaaaaaa ->
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)) {
      return;
    }
    if (x.f(
        new T() {
          int x;
        })) {
      return;
    }
    if (x.f(
            new T() {
              int x;
            })
        && c) {
      return;
    }
    if (new T() {
      int x;
    }.foo()) {
      return;
    }
    if (x.f(
        switch (x) {
          default -> 1;
        })) {
      return;
    }
    return x.f(
            new T() {
              int x;
            })
        && c;
    (x.f(() -> a))
        .b(b -> {
          a();
        })
        .c();
    ((x.f(() -> {
      a();
    })))
        .b();
    (f(() -> {
      a();
    })
            + 1)
        .b();
    (() -> {
          a();
        })
        .b();
    ((T)
            () -> {
              a();
            })
        .b();
    (new X()
            .b(() -> {
              a();
            }))
        .c();
    (new X()
            .b(b)
            .b(() -> {
              a();
            }))
        .c();
    (new X() {
          int b;
        })
        .c();
    (c
            ? x.f(() -> {
              a();
            })
            : d)
        .c();
  }
}
