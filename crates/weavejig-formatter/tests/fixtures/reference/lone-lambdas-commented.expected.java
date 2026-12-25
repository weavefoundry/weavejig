class A {
  void m() {
    EqualsTester tester =
        new EqualsTester(/* itemReporter= */ item -> {
          List<Object> factoryArgs = argGroups.get(item.groupNumber).get(item.itemNumber);
        });
    f(/* itemReporter= */ item -> {
      g();
    });
    f(/* itemReporter= */ item -> g());
    f(/* itemReporter= */ item ->
        gaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb));
    foo.call(
        waiter.waitFor((DeferredCloser closer, TestCloseable v1, TestCloseable v2, String v3) -> {
          awaitUninterruptibly(futureCancelled);
        }),
        executor);
    foo.call(
        waiter.waitFor(
            (DeferredCloser closer, TestCloseable v1, TestCloseable v2, String v3, String v333) -> {
              awaitUninterruptibly(futureCancelled);
            }),
        executor);
    foo.call(
        waiter.waitFor((DeferredCloser closer, TestCloseable v1, TestCloseable v2) -> {
          awaitUninterruptibly(futureCancelled);
        }),
        executor);
    foo.call(
        waiter.waitForAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA(
            (DeferredCloser closer, TestCloseable v1, TestCloseable v2) -> {
              awaitUninterruptibly(futureCancelled);
            }));
    foo.call(
        waiter.waitForAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA(
            (closer, v1, v222222222222222222222222222222222) -> {
              awaitUninterruptibly(futureCancelled);
            }));
    InterceptorCall.ofVoid(
        (InvocationInterceptor interceptor,
            InvocationInterceptor.Invocation<@Nullable Void> wrappedInvocation) ->
            interceptor.interceptDynamicTest(
                wrappedInvocation, dynamicTestInvocationContext, extensionContext));
    InterceptorCall.ofVoid(
        (InvocationInterceptor interceptor, Invocation<@Nullable Void> wrappedInvocation) ->
            interceptor.interceptDynamicTest(
                wrappedInvocation, dynamicTestInvocationContext, extensionContext));
    if (operation.safeTryCompleteOrElse(
        () -> {
          a();
        })) {
      return;
    }
    if (operation.safeTryCompleteOrElse(
            () -> {
              a();
              b();
            })
        && b) {
      return;
    }
    while (operation.safeTryCompleteOrElse(
        () -> {
          a();
          b();
        })) {
      return;
    }
    doAnswer(
            invocation -> {
              a();
              return null;
            })
        .when(client);
    doAnswer(
            invocation -> {
              a();
              return null;
            })
        .when(client)
        .b(ccccccccccccccccccccccccccccccccccccccc)
        .ddddddddddddddddddddd(eeeeeeeeeeeeee);
    // some comment
    doAnswer(
            invocation -> {
              a();
              return null;
            })
        .when(client)
        .b(ccccccccccccccccccccccccccccccccccccccc)
        .ddddddddddddddddddddd(eeeeeeeeeeeeee);
    (new Thread(() -> {
      a();
      b();
    }))
        .start();
    new Thread(
            () -> {
              a();
              b();
            })
        .start();
  }
}
