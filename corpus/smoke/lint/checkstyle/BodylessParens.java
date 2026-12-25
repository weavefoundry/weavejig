package com.example.smoke.lint.checkstyle;
interface BodylessParens {
  void a(
      int a
  );
  void b(
      int a
    );
  void c(
      int a
   );
  void d(
      int a
      );
  default void e(
      int a
    ) {
  }
  default void f(
      int a
  ) {
    foo(
        1
    );
    foo(
        1
      );
    if (
        a
      ) {
    }
    while (
        a
      ) {
    }
    int x = foo(
        1
      );
    new Foo(
        1
      );
    try (A y = z
      ) {
    }
    for (int i : a
      ) {
    }
    switch (a
      ) {
    }
    synchronized (a
      ) {
    }
    foo((
        1
      ));
    foo(() -> {
    }
      );
    int[] w = {
        1
      };
  }
  @A(
      1
    )
  void g();
}
class IP2 {
  IP2(
      int a
    ) {
    this(
        1
      );
  }
}
record IP3(
    int a
  ) {
}
abstract class IP4 {
  abstract void a(
      int a
        );
  abstract void b(
        );
  abstract void c(
      int a
        )
      throws E;
  native void d(int a
        );
  @interface X { int x(
       ); }
}
interface IP5 {
  void a(
      int a
);
  void b(
      int a
) throws E;
  <T> void c(
      int a
   )
  throws E;
  void d(
      int a
   )
      throws E;
  @A
  void e(
          );
  int f(int a, int b
          );
}
