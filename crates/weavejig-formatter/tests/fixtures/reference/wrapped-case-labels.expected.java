class A {
  void f() {
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      A.B,
      'c',
      SOME_CONSTANT,
      FOO,
      SOME_CONSTANT,
      -1:
        a();
    }
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      A.B,
      'c',
      SOME_CONSTANT,
      FOO,
      SOME_CONSTANT:
        a();
    }
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      A.B,
      SOME_CONSTANT,
      FOO,
      SOME_CONSTANT:
        a();
    }
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME:
        a();
    }
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      ANOTHER_VERY_LONG_CONSTANT_NAME,
      1:
        a();
    }
    switch (a) {
      case ANOTHER_VERY_LONG_CONSTANT_NAME,
          ANOTHER_VERY_LONG_CONSTANT_NAME,
          ANOTHER_VERY_LONG_CONSTANT_NAME ->
          a();
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifier)
          when a -> {}
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifieeee) -> {}
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifieeeee) -> {}
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifiee)
          when a -> {}
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifie)
          when a -> {}
      case Foo.Bar(
              Foo.Bar(@A Foo f, Foo.Bar aLongBindingName),
              SomeVeryLongTypeName someLongIdentifi)
          when a -> {}
      case Foo.Bar(Foo.Bar(@A Foo f, Foo.Bar aLongBindingName), SomeVeryLongTypeName someLongIden)
          when a -> {}
      case Foo.Bar(
              Foo.Bar aLongBindingName,
              SomeVeryLongTypeName someLongIdentifieeeeeeeeeeeeeeeeeeeeeee)
          when a -> {}
      case Foo.Bar(
              Foo.Bar aLongBindingName,
              SomeVeryLongTypeName someLongIdentifieeeeeeeeeeeeeeeeeeeeee)
          when a -> {}
      case Foo.Bar(
              Foo.Bar aLongBindingName,
              SomeVeryLongTypeName someLongIdentifieeeeeeeeeeeeeeeeeeeee)
          when a -> {}
      case Foo.Bar(
              Foo.Bar aLongBindingName,
              SomeVeryLongTypeName someLongIdentifieeeeeeeeeeeeeeeeeeee)
          when a -> {}
    }
  }
}
