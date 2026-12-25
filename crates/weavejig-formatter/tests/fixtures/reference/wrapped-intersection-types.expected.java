class A<
    T extends
        SomeVeryLongTypeNameeeeeeeeeeeeeeeeeeee<
                Fooooooooooooooooooooo, Barrrrrrrrrrrrrrrrrrrrrrrrrrrr>
            & SomeClass> {}

class A<
    T extends
        Foo<
                AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame,
                Barrrrrrrrrrrrrrr,
                Foo,
                AnotherVeryLongExceptionTypeName,
                Bar>
            & SomeClass> {}

class A<
    T extends
        Foo<
                AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame,
                Barrrrrrrrrrrrrrr,
                Foo,
                AnotherVeryLongExceptionTypeName,
                Bar>
            & SomeClass & Fooooo> {}

class A<
    T extends Foo<AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame, Barrrrrrrrrrrrrrr>,
    U> {}

class A<
    T extends
        Foo & AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame & Barrrrrrrrrrrrrrr
            & Foooooooooooooooo & Barrrrrrrr> {}

class A {
  <
          T extends
              Foo<
                      AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame,
                      Barrrrrrrrrrrrrrr,
                      Foo,
                      AnotherVeryLongExceptionTypeName,
                      Bar>
                  & SomeClass>
      void f() {}

  Object x =
      (Foo<
                  AnotherVeryLongExceptionTypeNaaaaaaaaaaaaaaaaaaaaaaaaaaame,
                  Barrrrrrrrrrrrrrr,
                  Foo,
                  AnotherVeryLongExceptionTypeName,
                  Bar>
              & SomeClass)
          x;
}
