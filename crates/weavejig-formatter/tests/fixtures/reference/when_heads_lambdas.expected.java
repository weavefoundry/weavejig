class A {
  void f() {
    when(runtime.scheduleReadOperation(() -> {
      foo();
    }))
        .thenReturn(1);
    when(foo(() -> {
      foo();
    }))
        .thenReturn(1);
    when(foo(
            1,
            () -> {
              foo();
            }))
        .thenReturn(1);
    when(foo(
            new Foo() {
              int x;
            }))
        .thenReturn(1);
    when(foo(
            new Foo[] {
              aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
              aaaaaaaaaaaaaaaaaaaaaaaaaaa,
              aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
            }))
        .thenReturn(1);
    when(
            () -> {
              foo();
            })
        .thenReturn(1);
    when(x ->
            foooooooooooooooooooooooooooooooooooooooo(
                ooooooooooooooooooooooooooooooooooooooooooooo))
        .thenReturn(1);
    when(foo(x ->
        foooooooooooooooooooooooooooooooooooooooo(ooooooooooooooooooooooooooooooooooooooooooooo)))
        .thenReturn(1);
    when(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
            + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb)
        .thenReturn(1);
    when(runtime
            .fooooooooooooooooooooooooooo(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)
            .baaaaaaaaaaaaaaaaaaaaaaaar(1))
        .thenReturn(1);
    when(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
            ? aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
            : baaaaaaaaaaaaaaaaaaaaaaaar(1))
        .thenReturn(1);
    when(new Foo() {
          int x;
        })
        .thenReturn(1);
    when(new Foo() {
          int x;
        }.fooo())
        .thenReturn(1);
    when( // foo
        runtime.fooo())
        .thenReturn(1);
    when(
        /* foo */ runtime.fooo(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa))
        .thenReturn(1);
    given(
            runtime.scheduleReadOperation(() -> {
              foo();
            }))
        .willReturn(1);
    given(
            foo(
                1,
                () -> {
                  foo();
                }))
        .willReturn(1);
    int x =
        when(runtime.scheduleReadOperation(() -> {
          foo();
        }))
            .thenReturn(1);
    foo(
        1,
        when(runtime.scheduleReadOperation(() -> {
          foo();
        }))
            .thenReturn(1));
    foo.when(
            runtime.scheduleReadOperation(() -> {
              foo();
            }))
        .thenReturn(1);
  }
}
