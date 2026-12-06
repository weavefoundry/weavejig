package com.example.smoke.lint.takeover;

class IllegalIdentifiers$ {
  int var;
  int a$b;
  int record, yield, permits, sealed;
  void $m(int p$) {}
  enum E$ { A$ }
  @interface An$ { int v$(); }
  record R$(int c$) {}
  interface I$ {}
  <T$> void g() {}
  void n(Object o) {
    if (o instanceof String s$) {}
    java.util.function.IntUnaryOperator f = x$ -> x$;
    java.util.function.IntBinaryOperator g = (int y$, int z$) -> 1;
    try {} catch (Exception e$) {}
    for (int i$ = 0; ; ) {}
    try (java.io.InputStream in$ = null) {} catch (Exception e) {}
    int UPPER = 1;
    label$: for (;;) {}
  }
  IllegalIdentifiers$(int q$) {}
}
