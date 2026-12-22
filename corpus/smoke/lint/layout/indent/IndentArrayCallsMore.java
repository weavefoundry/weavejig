class IndentArrayCallsMore {
    void m() {
        foo(X.class, () -> {
           a();
         }
        );
        foo(() -> {
           a();
         },
            1);
        foo(() -> {
           a();
         }, 1);
        foo(() -> {
           a();
         }
            , 1);
        Object o = foo(() -> {
           a();
         }
        );
        return foo(() -> {
           a();
         }
        );
        foo(new Object() {
           int f;
         }
        );
        foo(bar(() -> {
           a();
         }
        ));
        foo(bar(() -> {
           a();
         })
        );
    }
}
