class A {
  void f() {
    switch (a) {
      case Pair<A, B>(
          var x,
          Foo(),
          SomeVeryLongTypeName(var _, final Foo f, SomeVeryLongTypeName someLongIdentifier)):
        a();
      case Pair<A, B>(
          var x,
          Foo(),
          SomeVeryLongTypeName(var _, final Foo f, SomeVeryLongTypeName someLongIdentifier))
      when a:
        a();
      case Pair<A, B>(
          var x,
          Foo(),
          SomeVeryLongTypeName(var _, SomeVeryLongTypeName someLongIdentifier))
      when aaaaa
          && bbbbbbbbbbbbbbbbbbbbb
          && cccccccccccccccccccccccccccccc
          && dddddddddddddddddddddd:
        a();
      case Pair<A, B>(var _, Fooooooooooooooooooooooooooooooooooooo _),
      Pair<A, B>(var _, Fooooooooooooooooooooooooooooooooooooo _):
        a();
      case SomeVeryLongTypeNameeeeeeeeeeeeeeeeeeeeee<
              Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbb>
          a:
        a();
    }
    switch (a) {
      case Pair<A, B>(var _, Fooooooooooooooooooooooooooooooooooooo _),
          Pair<A, B>(var _, Fooooooooooooooooooooooooooooooooooooo _) -> {}
      case Pair<A, B>(
              var x,
              Foo(),
              SomeVeryLongTypeName(var _, SomeVeryLongTypeName someLongIdentifier))
          when aaaaa
              && bbbbbbbbbbbbbbbbbbbbb
              && cccccccccccccccccccccccccccccc
              && dddddddddddddddddddddd -> {}
      case SomeVeryLongTypeNameeeeeeeeeeeeeeeeeeeeee<
                  Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbb>
              a ->
          a();
    }
  }
}
