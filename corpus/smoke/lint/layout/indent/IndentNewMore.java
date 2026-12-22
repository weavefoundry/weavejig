class IndentNewMore {
    void m() {
        A.B a =
            new A.B(
            x,
            y.z(),
                w);
        Foo b =
            new Foo<A>(
            x,
                w);
        Foo c =
            new a.b.Foo(
            x,
                w);
        foo(
            new A.B(
            x,
                y));
        Foo d = new A.B(
          x,
            y);
        return new A.B(
          x,
            w);
    }
    Object n() {
        return (Foo)
          new Foo(1);
    }
    Object o() {
        Foo f = (Foo)
          new Foo(1);
        Foo g = (Foo)
            new Foo(1) {
            int a;
                int b;
            };
        return x
            ? new Foo(
            1)
            : new Bar(
                2);
    }
}
