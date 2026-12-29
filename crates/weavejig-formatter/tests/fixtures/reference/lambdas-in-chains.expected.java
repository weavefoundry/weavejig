class C0 {
  void f() {
    f(
        f(1).stream().stream(
            switch (x) {
              case 1 -> 2;
              default -> 3;
            }));
  }
}

class C1 {
  Object v =
      longName.x.stream(
          new Foo() {
            int x;
          })
          .stream();
}

class C2 {
  Object v =
      a[0].x.m(
          1,
          x -> {
            a();
          });
}

class C3 {
  void f() {
    x =
        a
            && a[0].x.m(
                switch (x) {
                  case 1 -> 2;
                  default -> 3;
                });
  }
}

class C4 {
  void f() {
    x =
        a
            && foo.stream(
                    switch (x) {
                      case 1 -> 2;
                      default -> 3;
                    })
                .x
                .m();
  }
}

class C5 {
  void f() {
    return foo.<A>m()
        .m(1)[0]
        .m(
            new Foo() {
              int x;
            });
  }
}

class C6 {
  void f() {
    return f(1).stream(x ->
        bbbbbbbbbbbbbbbbbbbbbbbbb(
            cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
        .stream(
            new int[] {
              1, 2,
            });
  }
}

class C7 {
  void f() {
    x =
        a
            && "s"
                .x
                .m(
                    new int[] {
                      1, 2,
                    })
                .of(
                    b(x -> {
                      a();
                    }));
  }
}

class C8 {
  void f() {
    x =
        a
            && (a)
                .stream()
                    .m((a, b) -> {
                      a();
                    })
                    .stream(
                        x -> {
                          a();
                        },
                        1);
  }
}

class C9 {
  void f() {
    f(
        f(1).stream(x ->
            bbbbbbbbbbbbbbbbbbbbbbbbb(
                cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee)));
  }
}

class C10 {
  Object v =
      this.m(
              1,
              x -> {
                a();
              })
          .m(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee));
}

class C11 {
  Object v =
      foo.stream(1)
          .of(
              new int[] {
                1, 2,
              });
}

class C12 {
  void f() {
    if (longName
        .x
        .m(
            new Foo() {
              int x;
            })
        .of(
            b(x -> {
              a();
            }))
        .x
        .m(
            switch (x) {
              case 1 -> 2;
              default -> 3;
            })) {}
  }
}

class C13 {
  void f() {
    f(
        this.m(
                b(x -> {
                  a();
                }))
            .stream(
                new int[] {
                  1, 2,
                })[0]);
  }
}

class C14 {
  Object v =
      f(1).x
          .m(
              new int[] {
                1, 2,
              })
          .x
          .m(1);
}

class C15 {
  Object v =
      Foo.x
          .m(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .of(1);
}

class C16 {
  Object v =
      foo.<A>m().stream(
              x -> {
                a();
              },
              1)
          .x
          .m(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              })
          .of(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              });
}

class C17 {
  Object v =
      longName
          .x
          .stream("a" + "b")[0]
          .stream(
              new int[] {
                1, 2,
              })[0];
}

class C18 {
  Object v =
      f(1).x
          .m(
              1,
              x -> {
                a();
              })[0];
}

class C19 {
  void f() {
    f(
        new Foo()
            .stream(x -> {
              a();
            })
                .of("a" + "b")
                .x
                .m(
                    switch (x) {
                      case 1 -> 2;
                      default -> 3;
                    }));
  }
}

class C20 {
  Object v =
      f(1).of(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              })
          .m(
              new int[] {
                1, 2,
              });
}

class C21 {
  void f() {
    x =
        a
            && foo.x.m(
                x -> {
                  a();
                },
                1);
  }
}

class C22 {
  Object v =
      foo.<A>m()
          .of(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              })
          .x
          .m(1)
          .of(x ->
              y -> {
                a();
              });
}

class C23 {
  Object v =
      (a)
          .x.m(1).stream(
              1,
              x -> {
                a();
              });
}

class C24 {
  void f() {
    x =
        a
            && "s"
                .x
                .m(
                    new Foo() {
                      int x;
                    })
                .x
                .m("a" + "b")
                .m(x ->
                    bbbbbbbbbbbbbbbbbbbbbbbbb(
                        cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee));
  }
}

class C25 {
  Object v =
      a[0].m(
          1,
          x -> {
            a();
          });
}

class C26 {
  Object v =
      f(1).stream(
              new Foo() {
                int x;
              })
          .x
          .m(1);
}

class C27 {
  void f() {
    return Foo.m(x ->
        bbbbbbbbbbbbbbbbbbbbbbbbb(
            cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
        .stream(
            b(x -> {
              a();
            }));
  }
}

class C28 {
  void f() {
    if (a[0].m(
        b(x -> {
          a();
        }))) {}
  }
}

class C29 {
  void f() {
    f(
        (a)
                .m(x -> {
                  a();
                })
                .x
                .m(
                    new Foo() {
                      int x;
                    })
                .stream()
                .x);
  }
}
