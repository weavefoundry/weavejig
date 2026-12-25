class Fixture {
  class P {
    void f() {
      x =
          Map.of(
              new ClientQuotaEntity(
                  Map.of(ClientQuotaEntity.USER, "foooo", ClientQuotaEntity.CLIENT_ID, "baz")),
              new ClientQuotaImage(Map.of(QuotaConfig.PRODUCER_BYTE_RATE_OVERRIDE_CONFIG, 100.0)),
              new ClientQuotaEntity(
                  Map.of(ClientQuotaEntity.USER, "bar", ClientQuotaEntity.CLIENT_ID, "baz")),
              new ClientQuotaImage(Map.of(QuotaConfig.PRODUCER_BYTE_RATE_OVERRIDE_CONFIG, 200.0)));
      x =
          Map.of(
              aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
                  .cccccccccccccccccccccccccccc(),
              new ClientQuotaImage(Map.of(QuotaConfig.PRODUCER_BYTE_RATE_OVERRIDE_CONFIG, 100.0)),
              new ClientQuotaEntity(
                  Map.of(ClientQuotaEntity.USER, "bar", ClientQuotaEntity.CLIENT_ID, "baz")),
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
                  + ccccccccccccccccccccccccccccccccc
                  + ddddddddddddd);
      if (aaaaaaaaaaaa) // c
      foo(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            cccccccccccccccc);
      if (aaaaaaaaaaaa) // c
      foo(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            () -> {
              foo();
            },
            cccccccccccccccc);
      if (aaaaaaaaaaaa) // c
      foo(() -> {
        foo();
      });
      if (aaaaaaaaaaaa) // c
      if (b) foo();
        else {
          bar();
        }
      else // c
      for (; ; ) {
          x();
        }
      while (x) // c
      try {
          a();
        } finally {
        }
      for (; ; ) // c
      foo()
            .bar()
            .baz()
            .aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa()
            .bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb();
      doAnswer(
          x -> {
            a();
            return b;
          })
          .when(client)
          .stream(any(), any(StreamCallback.class));
      doAnswer(
          x -> {
            a();
            return b;
          })
          .stream();
      doAnswer(
              x -> {
                a();
                return b;
              })
          .stream()
          .map(x);
      doAnswer(
              x -> {
                a();
                return b;
              })
          .toBuilder()
          .map(x);
      doAnswer(
              x -> {
                a();
                return b;
              })
          .foo()
          .stream()
          .map(x);
      doAnswer(1).when(client).stream(
          any(), any(StreamCallback.class), any(StreamCallback.class), any(StreamCallback.class));
      doAnswer(x -> foo(xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy))
          .foo()
          .stream()
          .map(x);
      foo
          .doAnswer(x -> {
            a();
            return b;
          })
          .foo()
          .stream()
          .map(x);
      // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc d
      // e
      // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc
      //      e
      // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc
      //      e           f
      //           x
      // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc ddd
      //  e
      // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc dddd
      //   e
      foo(); // aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb
             // cc    dddd   e
      //// aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc d
      // e
      //// aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc
      // dde
      //// aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc de
      //// aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc d
      // aaa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc dde
      // aaa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc
      // ddde
      // aaa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz aa bb cc
      // dddde
    }
  }

  class Q {
    void g() {
      x =
          Map.of(
              aaaaaaaaaaaa(bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb),
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb(ccccccccc),
              aaaaaaaaaaaa(bbbbbbbbb), bbbbbbbbbbbbbbbbbbbbb(ccccccccc));
      x =
          Map.of(
              aaaaaaaaaaaa(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  ccccccccccccccccccccccccccccccc,
                  ddddddddddddddddd),
              b,
              aaaaaaaaaaaa(bbbbbbbbb),
              bbbbbbbbbbbbbbbbbbbbb(ccccccccc));
      x =
          Map.of(
              a,
                  () -> {
                    foo();
                  },
              b,
                  () -> {
                    foo();
                  });
      x =
          Map.of(
              a,
              new Foo() {
                int x;
              },
              b,
              bbbbbbbbbbbbbbbbbbbbb(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  ccccccccccccccccccccccccccccccc,
                  ddddddddddddddddd));
    }
  }

  class S {
    void f() {
      foo(
          x -> {
            a();
          })
          .stream();
      foo(
              x -> {
                a();
              })
          .stream()
          .map(x);
      foo(
              x -> {
                a();
              })
          .bar()
          .stream()
          .map(x);
      foo
          .bar(x -> {
            a();
          })
          .stream();
      foo
          .bar(x -> {
            a();
          })
          .stream()
          .map(x);
      foo
          .bar(x -> {
            a();
          })
          .stream()
          .map(x)
          .foo();
      Foo.bar(
          x -> {
            a();
          })
          .stream();
      Foo.bar(
              x -> {
                a();
              })
          .stream()
          .map(x);
      Foo.bar(
              x -> {
                a();
              })
          .stream()
          .map(x)
          .foo();
      fooooooooo
          .bar(x -> {
            a();
          })
          .stream()
          .map(x)
          .foo();
      a
          .b
          .c(x -> {
            a();
          })
          .stream()
          .map(x)
          .foo();
      this.bar(
              x -> {
                a();
              })
          .stream()
          .map(x);
      x.stream(
              x -> {
                a();
              })
          .stream()
          .map(x);
      x.stream(
              x -> {
                a();
              })
          .map(x);
      x.toBuilder(
              x -> {
                a();
              })
          .build();
      foo
          .bar()
          .baz(x -> {
            a();
          })
          .stream()
          .map(x);
      new Foo(
              x -> {
                a();
              })
          .stream().map(x);
      new Foo(
              x -> {
                a();
              })
          .stream();
      new Foo(
              x -> {
                a();
              })
          .bar();
      new Foo()
              .bar(x -> {
                a();
              })
              .stream()
              .map(x);
      foo[1]
          .bar(x -> {
            a();
          })
          .stream()
          .map(x);
      foo
          .bar(x -> {
            a();
          })
          .stream()
          .map(x -> {
            b();
          });
      foo
          .bar(x -> {
            a();
          })
          .stream()
          .map(x -> {
            b();
          })
          .filter(y -> {
            c();
          });
      foo.bar().stream(
              x -> {
                a();
              })
          .map(x); // XX
      Foo.bar().stream(
              x -> {
                a();
              })
          .map(x);
      foo().stream(
              x -> {
                a();
              })
          .map(x);
      foo().stream(
              x -> {
                a();
              })
          .map(x)
          .stream(
              x -> {
                a();
              })
          .foo();
      foo.stream(x -> {
        a();
      });
      foo.bar().stream(x -> {
        a();
      }); // YY
      Foo.bar().stream(x -> {
        a();
      });
      Foo.stream(x -> {
        a();
      });
      x.stream(x -> {
        a();
      });
      this.stream(x -> {
        a();
      });
      new Foo()
          .stream(x -> {
            a();
          });
      foo().stream(x -> {
        a();
      });
      foo.stream(1).stream(x -> {
        a();
      });
      foo.stream()
          .map(x -> {
            b();
          })
          .filter(y -> {
            c();
          });
    }
  }

  class X1 {
    static
    class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecycleTestCase {}

    public static
    class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerCl {}

    public static class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInst
        extends Foo {}

    public static class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInst<
            T>
        extends Foo {}

    @A
    static
    class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyc {}

    class DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyceeeeeeeeeee {}

    static
    interface DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyc {}

    static enum
        DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyceeeeeeec {
      A
    }

    static
    record DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyceeeeee(
        int a) {}

    static @interface
    DefaultOrderAndExplicitOrderInstanceLevelExtensionRegistrationWithTestInstancePerClassLifecyceeeeee {}

    void f(
        int a, // x
        int b // y
        ) throws Exception {}

    void f(int b // y
        ) throws Exception;

    void f(int b // y
        ) {}

    void g() {
      Context context = new StandardContext() {
            // Nothing
          };
      Context context = new StandardContext() {
            /* Nothing */
          };
      context =
          new StandardContext() {
            // Nothing
          };
      foo(
          new StandardContext() {
            // Nothing
          });
      foo(
          new StandardContext() {
            // Nothing
          },
          1);
      return new StandardContext() {
        // Nothing
      };
      x =
          Map.of(
              new ClientQuotaEntity(
                  Map.of(ClientQuotaEntity.USER, "foooo", ClientQuotaEntity.CLIENT_ID, "bazzzz")),
              a,
              new ClientQuotaEntity(
                  Map.of(ClientQuotaEntity.USER, "bar", ClientQuotaEntity.CLIENT_ID, "baz")),
              b);
    }
  }
}
