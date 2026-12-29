class A {
  void f() {
    if (someObjectToBeMatched
        instanceof Foo.Bar(Foo.Bar aLongBindingName, SomeVeryLongTypeName someLongIde)) {}
    if (someObjectToBeMatched
            instanceof Foo.Bar(Foo.Bar aLongBindingName, SomeVeryLongTypeName someLongIde)
        && a) {}
    if (someObjectToBeMatched
        instanceof Foo.Bar(SomeVeryLongTypeName someLongIdeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee)) {}
    if (x
            instanceof
            Foo.Bar(
                Foo.Bar aLongBindingName,
                Foo.Bar(var x, SomeVeryLongTypeName someLongIde, Foo.Bar a))
        && a) {}
    boolean b =
        someObjectToBeMatched
            instanceof Foo.Bar(Foo.Bar aLongBindingName, SomeVeryLongTypeName someLongIde);
    boolean b =
        someObjectToBeMatched instanceof Foo.Bar(Foo.Bar aLongBindingName, SomeVeryLongTypeName s)
            && a;
    return x
        instanceof
        Foo.Bar(
            Foo.Bar aLongBindingName,
            SomeVeryLongTypeName someLongIde,
            Bar.Foo foo,
            Foo barrrrr);
  }
}
