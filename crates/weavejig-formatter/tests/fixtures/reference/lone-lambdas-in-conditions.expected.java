class A {
  void m() {
    if (f(
        () -> {
          a();
        })) {
      return;
    }
    if (x.f(
        () -> {
          a();
        })) {
      return;
    }
    if (x.y.f(
        () -> {
          a();
        })) {
      return;
    }
    if (X.f(
        () -> {
          a();
        })) {
      return;
    }
    if (this.f(
        () -> {
          a();
        })) {
      return;
    }
    if (!f(
        () -> {
          a();
        })) {
      return;
    }
    if (!x.f(
        () -> {
          a();
        })) {
      return;
    }
    if (f(
            () -> {
              a();
            })
        > 1) {
      return;
    }
    if (x.f(
            () -> {
              a();
            })
        > 1) {
      return;
    }
    if (b
        > x.f(() -> {
          a();
        })) {
      return;
    }
    if (new X(
        () -> {
          a();
        })) {
      return;
    }
    if ((x.f(
        () -> {
          a();
        }))) {
      return;
    }
    if (b =
        x.f(() -> {
          a();
        })) {
      return;
    }
    if (x.f(
        b,
        () -> {
          a();
        })) {
      return;
    }
    if (b(
        x.f(() -> {
          a();
        }))) {
      return;
    }
    if (x.b(
        x.f(() -> {
          a();
        }))) {
      return;
    }
    while (x.f(
        () -> {
          a();
        })) {
      return;
    }
    do {} while (x.f(() -> {
      a();
    }));
    synchronized (
        x.f(() -> {
          a();
        })) {
      return;
    }
    switch (x.f(
        () -> {
          a();
        })) {
    }
    for (;
        x.f(() -> {
          a();
        }); ) {
      return;
    }
    for (A a :
        x.f(() -> {
          a();
        })) {
      return;
    }
    throw x.f(() -> {
      a();
    });
    return x.f(() -> {
      a();
    });
    return !x.f(() -> {
      a();
    });
    return (x.f(() -> {
      a();
    }));
    return x.f(() -> {
      a();
    })
        > 1;
    return a
        && x.f(() -> {
          a();
        });
    return a
        ? x.f(() -> {
          a();
        })
        : x.f(() -> {
          a();
        });
    return (T)
        x.f(() -> {
          a();
        });
    return y[
        x.f(() -> {
          a();
        })];
    assert x.f(() -> {
      a();
    });
    int b =
        x.f(() -> {
          a();
        });
    b =
        x.f(() -> {
          a();
        });
    b +=
        x.f(() -> {
          a();
        });
    x.f(() -> {
      a();
    });
    g(
        x.f(() -> {
          a();
        }));
    g(
        a,
        x.f(() -> {
          a();
        }));

    (x.f(() -> {
      a();
    }))
        .b();
    (x.f(() -> {
      a();
    }))
        .b()
        .c()
        .d();
    (new X(() -> {
      a();
    }))
        .b()
        .c()
        .d();
    ((T)
            x.f(() -> {
              a();
            }))
        .b();
    ((T)
            x.f(
                b,
                () -> {
                  a();
                }))
        .b();
    (x.f(
            b,
            () -> {
              a();
            }))
        .b();
    int[] c = {
      x.f(() -> {
        a();
      })
    };
    var x =
        new int[] {
          x.f(() -> {
            a();
          })
        };
    var x =
        new int
            [x.f(() -> {
              a();
            })];
    try (A a =
        x.f(() -> {
          a();
        })) {}
    try (A a =
            x.f(() -> {
              a();
            });
        A b =
            x.f(() -> {
              a();
            })) {}
  }
}
