class A {
  void f() {
    when(runtime.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    given(
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .willReturn(1);
    verify(
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    lenient()
        .when(
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    Mockito.when(
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    when(scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any(), a1))
        .thenReturn(1);
    when(new ScheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any(), a1))
        .thenReturn(1);
    when(runtime
            .foo()
            .scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    when(runtime.foo.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    when(this.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any(), a1))
        .thenReturn(1);
    when(
        runtime.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any(), a, a));
    when(
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()),
            a)
        .thenReturn(1);
    when(runtime.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .foo
        .thenReturn(1);
    when(runtime.scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1)
        .thenThrow(2);
    x =
        when(runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
            .thenReturn(1);
    Foo x =
        when(runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
            .thenReturn(1);
    foo(
        when(runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
            .thenReturn(1));
    when(runtime.scheduleReadOperation())
        .thenReturnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn(1111111);
    when(runtime.scheduleReadOperation(
            foo(ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any())))
        .thenReturn(1);
    when(runtime.scheduleReadOperation(
            ArgumentMatchers.eqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq("share")))
        .thenReturn(1);
    when(runtime.<Foo>scheduleReadOperation(
            ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
    when(runtime.scheduleReadOperation(() -> {
      foo();
    }))
        .thenReturn(1);
    when(runtime
            .scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any())
            .foo())
        .thenReturn(1);
    when((Foo)
            runtime.scheduleReadOperation(
                ArgumentMatchers.eq("share-group-describe"), ArgumentMatchers.any()))
        .thenReturn(1);
  }
}
