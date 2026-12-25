class C0 {
  void f() {
    foo(
        1,
"""
a
  b

c\
""");
  }
}

class C1 {
  void f() {
    final SomeVeryLongTypeName someLongIdentifier =
        switch ("some text") {
          case int i
          when buildSomethingLong():
            return;
        };
    label:
    for (; ; ) {

      final SomeVeryLongTypeName result = count;
      continue label;
    }
  }
}

class C2 {
  void f() {
    switch (b) {
      case FOO, 'c':
        return;
    }
  }
}

class C3 {
  void f() {
    {
      a.b(1)
          .c(
"""
""");
    }
    foo(
        """
        a \
        b
        """
            .formatted(1, 2),
        2);
    foo(
        1,
        """
        x
        y\s\
        """
            + 1);
  }
}

class C4 {
  void f() {
    while (String[].class) {}
    String s =
        """
        x
        y\s
        """
            .a()
            .b()
            .c();
    return switch (42) {
      case Foo.Bar(SomeVeryLongTypeName someLongIdentifier) -> {
        yield 1;
      }
      case @A Foo f -> {
        if (a) b();
        else c();
        String s =
            """

            """;
        return
"""
foo "bar" \n\
"""
            .a()
            .b()
            .c();

        yield 1;
      }
      case null, default -> {
        foo(
            1,
            """
            a
              b

            c
            """
                .a()
                .b()
                .c());
        yield 1;
      }
    };
  }
}

class C5 {
  void f() {
    switch ("some text") {
    }
    {
    }
  }
}

class C6 {
  void f() {
    switch (configuration) {
      case 'c' ->
          x.map(1.0f, 42, configuration).<Foo, Bar>stream(value)
              .length[a]
              .a(b, value)
              .addAll(value)
              .of(true)
              .toString(true, a, Foo, anotherVeryLongIdentifierName, Foo, SomeClass);

      case SomeVeryLongTypeName someLongIdentifier when true -> {
        a.b(1)
            .c(
"""
a \
b\
""",
                2);
      }
      case int i when a -> throw new Foo(configuration, x);
    }
  }
}

class C7 {
  void f() {
    if (value) {
    } else {
      String aLongVariableNameForThis = i;
    }
    switch (-anotherVeryLongIdentifierName) {
      case SomeVeryLongTypeName(Foo.Bar aLongBindingName):

      default:
        if (a) for (int x : y) b();
        else
          while (c)
            ;
    }
  }
}

class C8 {
  void f() {
    for (int i = anotherVeryLongIdentifierName, j = 0; result; i += SomeClass) {}
    foo =
        switch (Foo) {
          default:
            foo(
                1,
                """

                """
                    .formatted(1, 2),
                2);
            yield 1;
        };
  }
}

class C9 {
  void f() {
    foo(
        1,
        """
        x
        y\s
        """,
        2);
  }
}

class C10 {
  void f() {
    class X {}
    enum E {
      A,
      B
    }
    foo(
        """
        a
          b

        c
        """
            .a()
            .b()
            .c(),
        2);
  }
}

class C11 {
  void f() {
    while (String[].class) {}
    switch (forEach(0xFFL) | new Foo(b) | String[].class | null | b | new Foo().map(Foo)) {
      case Pair<A, B>():
        return;
    }
  }
}

class C12 {
  void f() {
    if (a) for (int x : y) b();
    else
      while (c)
        ;
    switch (addAll(b, 1.0f, 42).addAll(b).field.stream(foo, 1).setValue(result, "s", Foo, 1.0f)
        ? new ArrayList<String>()
        : (final Foo f) -> count) {
    }
  }
}

class C13 {
  void f() {
    int x =
        switch (++Foo.class) {
          case A.B -> {
            List<String> aLongVariableNameForThis = "s";
            String s =
                foo
                    + """
                    a
                      b

                    c\
                    """
                    + 1;
            {
              String s =
"""
""";
              foo(
                  1,
                  """
                  a \
                  b
                  """
                      + 1);

              String s =
                  """
                  a
                    b

                  c\
                  """
                      .a()
                      .b()
                      .c();
            }

            yield 1;
          }

          case Foo.Bar aLongBindingName when builder -> {
            yield 1;
          }
          case "some text", FOO -> {
            for (; ; )
              ;
            yield 1;
          }
        };
    return configuration;
    while (a) b();
  }
}

class C14 {
  void f() {
    if (a) return;
    switch (-String[].class) {
      case "some text", -1, 'c', A.B:
        break;
      case @A Foo f:
        {
        }
        return
"""
""";
        break;
    }
  }
}

class C15 {
  void f() {
    do {
      if (a) b();
      else c();
    } while (a);
    foo(
        """
        foo "bar" \n
        """,
        2);
    int x =
        switch (new int[builder]) {
          case List<String> xs when anotherVeryLongIdentifierName -> {
            do {
              String s =
                  """
                  foo "bar" \n\
                  """;
              String s =
                  """
                  a \
                  b\
                  """
                      .a()
                      .b()
                      .c();

            } while (a);
            do {
              foo(
                  """

                  """);
              String s =
                  """
                  foo "bar" \n
                  """
                      + 1;
              String s =
                  foo
                      + """
                      foo "bar" \n
                      """;

            } while (a);

            for (; ; )
              ;
            yield 1;
          }
        };
  }
}

class C16 {
  void f() {
    foo(
        1,
        """
        x
        y\s\
        """);
  }
}

class C17 {
  void f() {
    collect(b, "some text").INSTANCE.<Foo, Bar>setValue(Foo).collect(count, x);
    switch (SomeClass) {
      case 'c', SOME_CONSTANT -> {
        label:
        {
        }
        return """
        a \
        b\
        """
            .formatted(1, 2);

        String s =
            foo
                + """

                """
                    .a()
                    .b()
                    .c();
      }
    }
    label:
    for (; ; ) {
      SomeVeryLongTypeName result = result;
      do foo();
      while (a);
      continue label;
    }
  }
}

class C18 {
  void f() {
    label:
    for (; ; ) {
      while (a) b();
      continue label;
    }
  }
}

class C19 {
  void f() {
    a.b(1)
        .c(
            """
            a
              b

            c
            """
                .a()
                .b()
                .c(),
            2);
    switch (anotherVeryLongIdentifierName) {
      default -> {
        String s =
"""
"""
                .a()
                .b()
                .c();
        do {
          label:
          for (; ; ) {
            label:
            foo();
            T x = "a fairly long string literal here";

            if (a) b();
            continue label;
          }

        } while (a);
        foo(
            """
            a \
            b\
            """
                + 1);
      }
    }
  }
}

class C20 {
  void f() {
    label:
    while (true) {
      break label;
    }
  }
}

class C21 {
  void f() {
    interface I {
      void f();
    }
    new Foo()
        .buildSomethingLong("some text")
        .<Foo, Bar>with(builder, someLongIdentifier, i, value)
        .map(1, value)
        .map(x, Foo, value, i)
        .of(value, bar, foo, count, a, 0xFFL)
        .with(bar, 'c', 42)
        .computeIfAbsent(result, i, LONG_CONSTANT_NAME);
    String s =
        foo +
"""
""";
  }
}

class C22 {
  void f() {
    foo(
        1,
"""
"""
            + 1,
        2);

    final SomeVeryLongTypeName someLongIdentifier =
        switch (super.toString(Foo ? result : "a fairly long string literal here")
            .collect(
                new Foo(x) {
                  int x;
                })
            .thenReturn(addAll(42))
            .stream(forEach(Foo.class, null).setValue(x)["s"])
            .computeIfAbsent(anotherVeryLongIdentifierName ? this.field : String[].class)) {
          case null, default -> bar;
        };
  }
}

class C23 {
  void f() {
    foo.buildSomethingLong(1.0f, "some text", 1, 1, null, LONG_CONSTANT_NAME);
    this.toString()
        .map(a, Foo.class)
        .<String>setValue(
            "a fairly long string literal here",
            foo,
            Foo.class,
            configuration,
            42,
            LONG_CONSTANT_NAME)
        .<String>computeIfAbsent(1, this.field, "a fairly long string literal here")
        .filter(Foo);
  }
}

class C24 {
  void f() {
    foo(
        1,
        """
        x
        y\s
        """,
        2);
    foo(
        1,
"""
""");
  }
}

class C25 {
  void f() {
    @A
    class X {
      void f() {
        aLongLabel:
        foo();
      }
    }
  }
}

class C26 {
  void f() {
    return switch (a) {
      case Foo(List<String> xs, _) -> a == configuration;
      case final Foo f when forEach(b) -> {
        return foo::new;
        yield 1;
      }
      case int i -> _ -> {};
    };
  }
}

class C27 {
  void f() {
    String s =
        foo
            + """
            a
              b

            c
            """
                .a()
                .b()
                .c();
    switch (value) {
      case 1, 'c':
        aLongLabel:
        while (true) {
          break label;
        }
    }
  }
}

class C28 {
  void f() {
    enum E {
      A,
      B
    }
  }
}

class C29 {
  void f() {
    if (a) for (int x : y) b();
    else
      while (c)
        ;
  }
}
