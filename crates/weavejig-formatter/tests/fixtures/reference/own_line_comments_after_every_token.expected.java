class T {
  void m0_0() {
    a
        // c
        .b(c, d);
  }

  void m0_2() {
    a.b
        // c
        (c, d);
  }

  void m0_3() {
    a.b(
        // c
        c, d);
  }

  void m0_5() {
    a.b(
        c,
        // c
        d);
  }

  void m0_6() {
    a.b(
        c, d
        // c
        );
  }

  void m0_7() {
    a.b(c, d)
    // c
    ;
  }

  void m1_0() {
    x
        // c
        =
        y;
  }

  void m1_1() {
    x =
        // c
        y;
  }

  void m1_2() {
    x = y
    // c
    ;
  }

  void m2_0() {
    A
        // c
        x = y;
  }

  void m2_1() {
    A x
        // c
        = y;
  }

  void m2_2() {
    A x =
        // c
        y;
  }

  void m2_3() {
    A x = y
        // c
        ;
  }

  void m3_0() {
    x
        // c
        =
        a -> b;
  }

  void m3_1() {
    x =
        // c
        a -> b;
  }

  void m3_2() {
    x =
        a
        // c
        -> b;
  }

  void m3_3() {
    x =
        a ->
            // c
            b;
  }

  void m3_4() {
    x = a -> b
    // c
    ;
  }

  void m4_0() {
    x
        // c
        =
        a -> {
          b();
        };
  }

  void m4_1() {
    x =
        // c
        a -> {
          b();
        };
  }

  void m4_2() {
    x =
        a
        // c
        -> {
          b();
        };
  }

  void m4_3() {
    x =
        a ->
        // c
        {
          b();
        };
  }

  void m4_4() {
    x =
        a -> {
          // c
          b();
        };
  }

  void m4_5() {
    x =
        a -> {
          b
              // c
              ();
        };
  }

  void m4_6() {
    x =
        a -> {
          b(
              // c
              );
        };
  }

  void m4_7() {
    x =
        a -> {
          b()
          // c
          ;
        };
  }

  void m4_8() {
    x =
        a -> {
          b();
          // c
        };
  }

  void m4_9() {
    x =
        a -> {
          b();
        }
    // c
    ;
  }

  void m5_0() {
    foo
        // c
        (a -> b);
  }

  void m5_1() {
    foo(
        // c
        a -> b);
  }

  void m5_2() {
    foo(
        a
        // c
        -> b);
  }

  void m5_3() {
    foo(a ->
        // c
        b);
  }

  void m5_5() {
    foo(a -> b)
    // c
    ;
  }

  void m6_0() {
    foo
        // c
        (a -> b, c);
  }

  void m6_2() {
    foo(
        a
        // c
        -> b,
        c);
  }

  void m6_3() {
    foo(
        a ->
            // c
            b,
        c);
  }

  void m6_5() {
    foo(
        a -> b,
        // c
        c);
  }

  void m6_6() {
    foo(
        a -> b, c
        // c
        );
  }

  void m6_7() {
    foo(a -> b, c)
    // c
    ;
  }

  void m7_2() {
    foo(
        a
        // c
        -> {
          b();
        });
  }

  void m7_3() {
    foo(a ->
    // c
    {
      b();
    });
  }

  void m7_4() {
    foo(a -> {
      // c
      b();
    });
  }

  void m7_5() {
    foo(a -> {
      b
          // c
          ();
    });
  }

  void m7_6() {
    foo(a -> {
      b(
          // c
          );
    });
  }

  void m7_7() {
    foo(a -> {
      b()
      // c
      ;
    });
  }

  void m7_8() {
    foo(a -> {
      b();
      // c
    });
  }

  void m7_10() {
    foo(a -> {
      b();
    })
    // c
    ;
  }

  void m8_0() {
    foo
        // c
        (
        c,
        a -> {
          b();
        });
  }

  void m8_1() {
    foo(
        // c
        c,
        a -> {
          b();
        });
  }

  void m8_2() {
    foo(
        c
        // c
        ,
        a -> {
          b();
        });
  }

  void m8_3() {
    foo(
        c,
        // c
        a -> {
          b();
        });
  }

  void m8_4() {
    foo(
        c,
        a
        // c
        -> {
          b();
        });
  }

  void m8_5() {
    foo(
        c,
        a ->
        // c
        {
          b();
        });
  }

  void m8_6() {
    foo(
        c,
        a -> {
          // c
          b();
        });
  }

  void m8_7() {
    foo(
        c,
        a -> {
          b
              // c
              ();
        });
  }

  void m8_8() {
    foo(
        c,
        a -> {
          b(
              // c
              );
        });
  }

  void m8_9() {
    foo(
        c,
        a -> {
          b()
          // c
          ;
        });
  }

  void m8_10() {
    foo(
        c,
        a -> {
          b();
          // c
        });
  }

  void m8_11() {
    foo(
        c,
        a -> {
          b();
        }
        // c
        );
  }

  void m8_12() {
    foo(
        c,
        a -> {
          b();
        })
    // c
    ;
  }

  void m9_0() {
    x
        // c
        =
        a + b + c;
  }

  void m9_1() {
    x =
        // c
        a + b + c;
  }

  void m9_2() {
    x =
        a
            // c
            + b + c;
  }

  void m9_3() {
    x =
        a +
            // c
            b + c;
  }

  void m9_4() {
    x =
        a + b
            // c
            + c;
  }

  void m9_5() {
    x =
        a + b +
            // c
            c;
  }

  void m9_6() {
    x = a + b + c
    // c
    ;
  }

  void m10_0() {
    return
    // c
    a;
  }

  void m10_1() {
    return a
    // c
    ;
  }

  void m11_0() {
    return
    // c
    a.b().c();
  }

  void m11_1() {
    return a
        // c
        .b()
        .c();
  }

  void m11_2() {
    return a.
        // c
        b()
        .c();
  }

  void m11_4() {
    return a.b(
            // c
            )
        .c();
  }

  void m11_5() {
    return a.b()
        // c
        .c();
  }

  void m11_6() {
    return a.b()
        .
        // c
        c();
  }

  void m11_8() {
    return a.b()
        .c(
            // c
            );
  }

  void m11_9() {
    return a.b().c()
    // c
    ;
  }

  void m12_0() {
    if
    // c
    (a) {
      b();
    } else {
      c();
    }
  }

  void m12_1() {
    if (
    // c
    a) {
      b();
    } else {
      c();
    }
  }

  void m12_2() {
    if (a
    // c
    ) {
      b();
    } else {
      c();
    }
  }

  void m12_3() {
    if (a)
    // c
    {
      b();
    } else {
      c();
    }
  }

  void m12_4() {
    if (a) {
      // c
      b();
    } else {
      c();
    }
  }

  void m12_5() {
    if (a) {
      b
          // c
          ();
    } else {
      c();
    }
  }

  void m12_6() {
    if (a) {
      b(
          // c
          );
    } else {
      c();
    }
  }

  void m12_7() {
    if (a) {
      b()
      // c
      ;
    } else {
      c();
    }
  }

  void m12_8() {
    if (a) {
      b();
      // c
    } else {
      c();
    }
  }

  void m12_9() {
    if (a) {
      b();
    }
    // c
    else {
      c();
    }
  }

  void m12_10() {
    if (a) {
      b();
    } else
    // c
    {
      c();
    }
  }

  void m12_11() {
    if (a) {
      b();
    } else {
      // c
      c();
    }
  }

  void m12_12() {
    if (a) {
      b();
    } else {
      c
          // c
          ();
    }
  }

  void m12_13() {
    if (a) {
      b();
    } else {
      c(
          // c
          );
    }
  }

  void m12_14() {
    if (a) {
      b();
    } else {
      c()
      // c
      ;
    }
  }

  void m12_15() {
    if (a) {
      b();
    } else {
      c();
      // c
    }
  }

  void m13_0() {
    for
    // c
    (int i = 0; i < 1; i++) {
      a();
    }
  }

  void m13_1() {
    for (
        // c
        int i = 0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_2() {
    for (int
            // c
            i = 0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_3() {
    for (int i
            // c
            = 0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_4() {
    for (int i =
            // c
            0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_6() {
    for (int i = 0;
        // c
        i < 1;
        i++) {
      a();
    }
  }

  void m13_7() {
    for (int i = 0;
        i
            // c
            < 1;
        i++) {
      a();
    }
  }

  void m13_8() {
    for (int i = 0;
        i <
            // c
            1;
        i++) {
      a();
    }
  }

  void m13_9() {
    for (int i = 0;
        i < 1
        // c
        ;
        i++) {
      a();
    }
  }

  void m13_10() {
    for (int i = 0;
        i < 1;
        // c
        i++) {
      a();
    }
  }

  void m13_11() {
    for (int i = 0;
        i < 1;
        i
        // c
        ++) {
      a();
    }
  }

  void m13_12() {
    for (int i = 0; i < 1; i++
    // c
    ) {
      a();
    }
  }

  void m13_13() {
    for (int i = 0; i < 1; i++)
    // c
    {
      a();
    }
  }

  void m13_14() {
    for (int i = 0; i < 1; i++) {
      // c
      a();
    }
  }

  void m13_15() {
    for (int i = 0; i < 1; i++) {
      a
          // c
          ();
    }
  }

  void m13_16() {
    for (int i = 0; i < 1; i++) {
      a(
          // c
          );
    }
  }

  void m13_17() {
    for (int i = 0; i < 1; i++) {
      a()
      // c
      ;
    }
  }

  void m13_18() {
    for (int i = 0; i < 1; i++) {
      a();
      // c
    }
  }

  void m14_0() {
    for
    // c
    (A a : b) {
      c();
    }
  }

  void m14_1() {
    for (
    // c
    A a : b) {
      c();
    }
  }

  void m14_2() {
    for (A
        // c
        a : b) {
      c();
    }
  }

  void m14_3() {
    for (A a
        // c
        : b) {
      c();
    }
  }

  void m14_4() {
    for (A a :
        // c
        b) {
      c();
    }
  }

  void m14_5() {
    for (A a : b
    // c
    ) {
      c();
    }
  }

  void m14_6() {
    for (A a : b)
    // c
    {
      c();
    }
  }

  void m14_7() {
    for (A a : b) {
      // c
      c();
    }
  }

  void m14_8() {
    for (A a : b) {
      c
          // c
          ();
    }
  }

  void m14_9() {
    for (A a : b) {
      c(
          // c
          );
    }
  }

  void m14_10() {
    for (A a : b) {
      c()
      // c
      ;
    }
  }

  void m14_11() {
    for (A a : b) {
      c();
      // c
    }
  }

  void m15_0() {
    while
    // c
    (a) {
      b();
    }
  }

  void m15_1() {
    while (
    // c
    a) {
      b();
    }
  }

  void m15_2() {
    while (a
    // c
    ) {
      b();
    }
  }

  void m15_3() {
    while (a)
    // c
    {
      b();
    }
  }

  void m15_4() {
    while (a) {
      // c
      b();
    }
  }

  void m15_5() {
    while (a) {
      b
          // c
          ();
    }
  }

  void m15_6() {
    while (a) {
      b(
          // c
          );
    }
  }

  void m15_7() {
    while (a) {
      b()
      // c
      ;
    }
  }

  void m15_8() {
    while (a) {
      b();
      // c
    }
  }

  void m16_0() {
    x
        // c
        =
        a ? b : c;
  }

  void m16_1() {
    x =
        // c
        a ? b : c;
  }

  void m16_2() {
    x =
        a
            // c
            ? b
            : c;
  }

  void m16_3() {
    x =
        a
            ?
            // c
            b
            : c;
  }

  void m16_4() {
    x =
        a
            ? b
            // c
            : c;
  }

  void m16_5() {
    x =
        a
            ? b
            :
            // c
            c;
  }

  void m16_6() {
    x = a ? b : c
    // c
    ;
  }

  void m17_0() {
    new
    // c
    A(b);
  }

  void m17_2() {
    new A(
        // c
        b);
  }

  void m17_3() {
    new A(
        b
        // c
        );
  }

  void m17_4() {
    new A(b)
    // c
    ;
  }

  void m18_0() {
    x
        // c
        =
        new A<B>() {
          int c;
        };
  }

  void m18_1() {
    x =
        // c
        new A<B>() {
          int c;
        };
  }

  void m18_2() {
    x =
        new
        // c
        A<B>() {
          int c;
        };
  }

  void m18_4() {
    x =
        new A<
            // c
            B>() {
          int c;
        };
  }

  void m18_5() {
    x =
        new A<B
        // c
        >() {
          int c;
        };
  }

  void m18_7() {
    x =
        new A<B>(
            // c
            ) {
          int c;
        };
  }

  void m18_8() {
    x =
        new A<B>()
        // c
        {
          int c;
        };
  }

  void m18_9() {
    x =
        new A<B>() {
          // c
          int c;
        };
  }

  void m18_10() {
    x =
        new A<B>() {
          int
              // c
              c;
        };
  }

  void m18_11() {
    x =
        new A<B>() {
          int c
              // c
              ;
        };
  }

  void m18_12() {
    x =
        new A<B>() {
          int c;
          // c
        };
  }

  void m18_13() {
    x =
        new A<B>() {
          int c;
        }
    // c
    ;
  }

  void m19_0() {
    throw
    // c
    a;
  }

  void m19_1() {
    throw a
    // c
    ;
  }

  void m20_0() {
    x
        // c
        =
        (A) b;
  }

  void m20_1() {
    x =
        // c
        (A) b;
  }

  void m20_2() {
    x =
        (
            // c
            A)
            b;
  }

  void m20_3() {
    x =
        (A
            // c
            )
            b;
  }

  void m20_4() {
    x =
        (A)
            // c
            b;
  }

  void m20_5() {
    x = (A) b
    // c
    ;
  }

  void m21_0() {
    x
        // c
        =
        a instanceof B;
  }

  void m21_1() {
    x =
        // c
        a instanceof B;
  }

  void m21_2() {
    x =
        a
            // c
            instanceof B;
  }

  void m21_3() {
    x =
        a
            instanceof
            // c
            B;
  }

  void m21_4() {
    x = a instanceof B
    // c
    ;
  }

  void m22_2() {
    int[]
        // c
        x = {1, 2};
  }

  void m22_3() {
    int[] x
        // c
        = {1, 2};
  }

  void m22_5() {
    int[] x = {
      // c
      1, 2
    };
  }

  void m22_7() {
    int[] x = {
      1,
      // c
      2
    };
  }

  void m22_8() {
    int[] x = {1, 2
      // c
    };
  }

  void m22_9() {
    int[] x = {1, 2}
        // c
        ;
  }

  void m23_0() {
    x
        // c
        =
        a[b];
  }

  void m23_1() {
    x =
        // c
        a[b];
  }

  void m23_2() {
    x =
        a
            // c
            [b];
  }

  void m23_3() {
    x =
        a[
            // c
            b];
  }

  void m23_4() {
    x =
        a[b
            // c
            ];
  }

  void m23_5() {
    x = a[b]
    // c
    ;
  }

  void m24_0() {
    do
    // c
    {
      a();
    } while (b);
  }

  void m24_1() {
    do {
      // c
      a();
    } while (b);
  }

  void m24_2() {
    do {
      a
          // c
          ();
    } while (b);
  }

  void m24_3() {
    do {
      a(
          // c
          );
    } while (b);
  }

  void m24_4() {
    do {
      a()
      // c
      ;
    } while (b);
  }

  void m24_5() {
    do {
      a();
      // c
    } while (b);
  }

  void m24_6() {
    do {
      a();
    }
    // c
    while (b);
  }

  void m24_7() {
    do {
      a();
    } while
    // c
    (b);
  }

  void m24_8() {
    do {
      a();
    } while (
    // c
    b);
  }

  void m24_9() {
    do {
      a();
    } while (b
    // c
    );
  }

  void m24_10() {
    do {
      a();
    } while (b)
    // c
    ;
  }

  void m25_0() {
    switch
    // c
    (a) {
      case B:
        c();
    }
  }

  void m25_1() {
    switch (
    // c
    a) {
      case B:
        c();
    }
  }

  void m25_2() {
    switch (a
    // c
    ) {
      case B:
        c();
    }
  }

  void m25_3() {
    switch (a)
    // c
    {
      case B:
        c();
    }
  }

  void m25_4() {
    switch (a) {
      // c
      case B:
        c();
    }
  }

  void m25_5() {
    switch (a) {
      case
      // c
      B:
        c();
    }
  }

  void m25_6() {
    switch (a) {
      case B
      // c
      :
        c();
    }
  }

  void m25_7() {
    switch (a) {
      case B:
        // c
        c();
    }
  }

  void m25_8() {
    switch (a) {
      case B:
        c
            // c
            ();
    }
  }

  void m25_9() {
    switch (a) {
      case B:
        c(
            // c
            );
    }
  }

  void m25_10() {
    switch (a) {
      case B:
        c()
        // c
        ;
    }
  }

  void m25_11() {
    switch (a) {
      case B:
        c();
        // c
    }
  }

  void m26_0() {
    x
        // c
        =
        switch (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_1() {
    x =
        // c
        switch (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_2() {
    x =
        switch
        // c
        (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_3() {
    x =
        switch (
        // c
        a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_4() {
    x =
        switch (a
        // c
        ) {
          case B -> c();
          default -> d;
        };
  }

  void m26_5() {
    x =
        switch (a)
        // c
        {
          case B -> c();
          default -> d;
        };
  }

  void m26_6() {
    x =
        switch (a) {
          // c
          case B -> c();
          default -> d;
        };
  }

  void m26_7() {
    x =
        switch (a) {
          case
              // c
              B ->
              c();
          default -> d;
        };
  }

  void m26_9() {
    x =
        switch (a) {
          case B ->
              // c
              c();
          default -> d;
        };
  }

  void m26_10() {
    x =
        switch (a) {
          case B ->
              c
                  // c
                  ();
          default -> d;
        };
  }

  void m26_11() {
    x =
        switch (a) {
          case B ->
              c(
                  // c
                  );
          default -> d;
        };
  }

  void m26_12() {
    x =
        switch (a) {
          case B -> c()
          // c
          ;
          default -> d;
        };
  }

  void m26_13() {
    x =
        switch (a) {
          case B -> c();
          // c
          default -> d;
        };
  }

  void m26_15() {
    x =
        switch (a) {
          case B -> c();
          default ->
              // c
              d;
        };
  }

  void m26_16() {
    x =
        switch (a) {
          case B -> c();
          default -> d
          // c
          ;
        };
  }

  void m26_17() {
    x =
        switch (a) {
          case B -> c();
          default -> d;
            // c
        };
  }

  void m26_18() {
    x =
        switch (a) {
          case B -> c();
          default -> d;
        }
    // c
    ;
  }

  void m27_0() {
    try
    // c
    (A a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_1() {
    try (
    // c
    A a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_2() {
    try (A
        // c
        a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_3() {
    try (A a
        // c
        = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_4() {
    try (A a =
        // c
        b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_5() {
    try (A a = b
    // c
    ) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_6() {
    try (A a = b)
    // c
    {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_7() {
    try (A a = b) {
      // c
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_8() {
    try (A a = b) {
      c
          // c
          ();
    } catch (D | E e) {
      f();
    }
  }

  void m27_9() {
    try (A a = b) {
      c(
          // c
          );
    } catch (D | E e) {
      f();
    }
  }

  void m27_10() {
    try (A a = b) {
      c()
      // c
      ;
    } catch (D | E e) {
      f();
    }
  }

  void m27_11() {
    try (A a = b) {
      c();
      // c
    } catch (D | E e) {
      f();
    }
  }

  void m27_12() {
    try (A a = b) {
      c();
    }
    // c
    catch (D | E e) {
      f();
    }
  }

  void m27_13() {
    try (A a = b) {
      c();
    } catch
    // c
    (D | E e) {
      f();
    }
  }

  void m27_15() {
    try (A a = b) {
      c();
    } catch (D
        // c
        | E e) {
      f();
    }
  }

  void m27_16() {
    try (A a = b) {
      c();
    } catch (D
        |
        // c
        E e) {
      f();
    }
  }

  void m27_18() {
    try (A a = b) {
      c();
    } catch (D | E e
    // c
    ) {
      f();
    }
  }

  void m27_19() {
    try (A a = b) {
      c();
    } catch (D | E e)
    // c
    {
      f();
    }
  }

  void m27_20() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      // c
      f();
    }
  }

  void m27_21() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f
          // c
          ();
    }
  }

  void m27_22() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f(
          // c
          );
    }
  }

  void m27_23() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f()
      // c
      ;
    }
  }

  void m27_24() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f();
      // c
    }
  }

  void m28_0() {
    assert
        // c
        a
        : b;
  }

  void m28_1() {
    assert a
        // c
        : b;
  }

  void m28_2() {
    assert a
        :
        // c
        b;
  }

  void m28_3() {
    assert a : b
    // c
    ;
  }

  void m29_0() {
    a
        // c
        .b()
        .c()
        .d();
  }

  void m29_1() {
    a.
        // c
        b()
        .c()
        .d();
  }

  void m29_3() {
    a.b(
            // c
            )
        .c()
        .d();
  }

  void m29_4() {
    a.b()
        // c
        .c()
        .d();
  }

  void m29_5() {
    a.b()
        .
        // c
        c()
        .d();
  }

  void m29_7() {
    a.b()
        .c(
            // c
            )
        .d();
  }

  void m29_8() {
    a.b()
        .c()
        // c
        .d();
  }

  void m29_9() {
    a.b()
        .c()
        .
        // c
        d();
  }

  void m29_11() {
    a.b()
        .c()
        .d(
            // c
            );
  }

  void m29_12() {
    a.b().c().d()
    // c
    ;
  }

  void m30_0() {
    final
    // c
    A<B, C> x = y;
  }

  void m30_3() {
    final A<
            B
            // c
            ,
            C>
        x = y;
  }

  void m30_4() {
    final A<
            B,
            // c
            C>
        x = y;
  }

  void m30_5() {
    final A<B, C
        // c
        >
        x = y;
  }

  void m30_6() {
    final A<B, C>
        // c
        x = y;
  }

  void m30_7() {
    final A<B, C> x
        // c
        = y;
  }

  void m30_8() {
    final A<B, C> x =
        // c
        y;
  }

  void m30_9() {
    final A<B, C> x = y
        // c
        ;
  }

  void m31_0() {
    synchronized
    // c
    (a) {
      b();
    }
  }

  void m31_2() {
    synchronized (a
    // c
    ) {
      b();
    }
  }

  void m31_3() {
    synchronized (a)
    // c
    {
      b();
    }
  }

  void m31_4() {
    synchronized (a) {
      // c
      b();
    }
  }

  void m31_5() {
    synchronized (a) {
      b
          // c
          ();
    }
  }

  void m31_6() {
    synchronized (a) {
      b(
          // c
          );
    }
  }

  void m31_7() {
    synchronized (a) {
      b()
      // c
      ;
    }
  }

  void m31_8() {
    synchronized (a) {
      b();
      // c
    }
  }

  void m32_0() {
    a
        // c
        .<B>c(d);
  }

  void m32_2() {
    a
        .<
            // c
            B>
            c(d);
  }

  void m32_5() {
    a.<B>c
        // c
        (d);
  }

  void m32_6() {
    a.<B>c(
        // c
        d);
  }

  void m32_7() {
    a.<B>c(
        d
        // c
        );
  }

  void m32_8() {
    a.<B>c(d)
    // c
    ;
  }

  void m33_0() {
    x
        // c
        +=
        a && b || !c;
  }

  void m33_1() {
    x +=
        // c
        a && b || !c;
  }

  void m33_2() {
    x +=
        a
                // c
                && b
            || !c;
  }

  void m33_3() {
    x +=
        a &&
                // c
                b
            || !c;
  }

  void m33_4() {
    x +=
        a && b
            // c
            || !c;
  }

  void m33_5() {
    x +=
        a && b ||
            // c
            !c;
  }

  void m33_7() {
    x += a && b || !c
    // c
    ;
  }

  void m34_1() {
    foo(
            // c
            a, (B) c)
        .d(e);
  }

  void m34_3() {
    foo(
            a,
            // c
            (B) c)
        .d(e);
  }

  void m34_4() {
    foo(
            a,
            (
                // c
                B)
                c)
        .d(e);
  }

  void m34_5() {
    foo(
            a,
            (B
                // c
                )
                c)
        .d(e);
  }

  void m34_6() {
    foo(
            a,
            (B)
                // c
                c)
        .d(e);
  }

  void m34_7() {
    foo(
            a, (B) c
            // c
            )
        .d(e);
  }

  void m34_8() {
    foo(a, (B) c)
        // c
        .d(e);
  }

  void m34_9() {
    foo(a, (B) c)
        .
        // c
        d(e);
  }

  void m34_11() {
    foo(a, (B) c)
        .d(
            // c
            e);
  }

  void m34_12() {
    foo(a, (B) c)
        .d(
            e
            // c
            );
  }

  void m34_13() {
    foo(a, (B) c).d(e)
    // c
    ;
  }

  void m35_0() {
    x
        // c
        =
        new int[] {a};
  }

  void m35_1() {
    x =
        // c
        new int[] {a};
  }

  void m35_2() {
    x =
        new
            // c
            int[] {a};
  }

  void m35_3() {
    x =
        new int
            // c
            [] {a};
  }

  void m35_4() {
    x =
        new int[
            // c
            ] {a};
  }

  void m35_6() {
    x =
        new int[] {
          // c
          a
        };
  }

  void m35_7() {
    x =
        new int[] {a
          // c
        };
  }

  void m35_8() {
    x = new int[] {a}
    // c
    ;
  }

  void m36_0() {
    x
        // c
        =
        new A[b];
  }

  void m36_1() {
    x =
        // c
        new A[b];
  }

  void m36_2() {
    x =
        new
            // c
            A[b];
  }

  void m36_3() {
    x =
        new A
            // c
            [b];
  }

  void m36_4() {
    x =
        new A[
            // c
            b];
  }

  void m36_5() {
    x =
        new A[b
            // c
            ];
  }

  void m36_6() {
    x = new A[b]
    // c
    ;
  }

  void m37_1() {
    break a
    // c
    ;
  }

  void m38_2() {
    this.a
        // c
        =
        b;
  }

  void m38_3() {
    this.a =
        // c
        b;
  }

  void m38_4() {
    this.a = b
    // c
    ;
  }

  void m39_0() {
    x
        // c
        =
        a::b;
  }

  void m39_1() {
    x =
        // c
        a::b;
  }

  void m39_2() {
    x =
        a
            // c
            ::b;
  }

  void m39_3() {
    x =
        a
            ::
            // c
            b;
  }

  void m39_4() {
    x = a::b
    // c
    ;
  }

  int z0_0;

  void
      // c
      a(B c, D d) throws E, F {
    g();
  }

  int z0_1;

  void a
      // c
      (B c, D d) throws E, F {
    g();
  }

  int z0_2;

  void a(
      // c
      B c, D d) throws E, F {
    g();
  }

  int z0_3;

  void a(
      B
          // c
          c,
      D d)
      throws E, F {
    g();
  }

  int z0_4;

  void a(
      B c
          // c
          ,
      D d)
      throws E, F {
    g();
  }

  int z0_5;

  void a(
      B c,
      // c
      D d)
      throws E, F {
    g();
  }

  int z0_6;

  void a(
      B c,
      D
          // c
          d)
      throws E, F {
    g();
  }

  int z0_7;

  void a(B c, D d
      // c
      ) throws E, F {
    g();
  }

  int z0_8;

  void a(B c, D d)
      // c
      throws E, F {
    g();
  }

  int z0_9;

  void a(B c, D d)
      throws
          // c
          E,
          F {
    g();
  }

  int z0_10;

  void a(B c, D d)
      throws E
          // c
          ,
          F {
    g();
  }

  int z0_11;

  void a(B c, D d)
      throws E,
          // c
          F {
    g();
  }

  int z0_13;

  void a(B c, D d) throws E, F {
    // c
    g();
  }

  int z0_14;

  void a(B c, D d) throws E, F {
    g
        // c
        ();
  }

  int z0_15;

  void a(B c, D d) throws E, F {
    g(
        // c
        );
  }

  int z0_16;

  void a(B c, D d) throws E, F {
    g()
    // c
    ;
  }

  int z0_17;

  void a(B c, D d) throws E, F {
    g();
    // c
  }

  int z1_0;

  @
  // c
  A
  void b();

  int z1_1;

  @A
  // c
  void b();

  int z1_2;

  @A
  void
      // c
      b();

  int z1_3;

  @A
  void b
      // c
      ();

  int z1_4;

  @A
  void b(
      // c
      );

  int z1_5;

  @A
  void b()
      // c
      ;

  int z2_0;

  @
  // c
  A(b = c)
  int d = e;

  int z2_2;

  @A(
      // c
      b = c)
  int d = e;

  int z2_3;

  @A(
      b
          // c
          =
          c)
  int d = e;

  int z2_4;

  @A(
      b =
          // c
          c)
  int d = e;

  int z2_5;

  @A(
      b = c
      // c
      )
  int d = e;

  int z2_6;

  @A(b = c)
  // c
  int d = e;

  int z2_7;

  @A(b = c)
  int
      // c
      d = e;

  int z2_8;

  @A(b = c)
  int d
      // c
      = e;

  int z2_9;

  @A(b = c)
  int d =
      // c
      e;

  int z2_10;

  @A(b = c)
  int d = e
      // c
      ;

  int z3_0;
  int
      // c
      a,
      b = c;
  int z3_1;
  int a
      // c
      ,
      b = c;
  int z3_2;
  int a,
      // c
      b = c;
  int z3_3;
  int a,
      b
      // c
      = c;
  int z3_4;
  int a,
      b =
          // c
          c;
  int z4_0;

  T
      // c
      (b c) {
    d();
  }

  int z4_1;

  T(
      // c
      b c) {
    d();
  }

  int z4_2;

  T(
      b
          // c
          c) {
    d();
  }

  int z4_3;

  T(b c
      // c
      ) {
    d();
  }

  int z4_5;

  T(b c) {
    // c
    d();
  }

  int z4_6;

  T(b c) {
    d
        // c
        ();
  }

  int z4_7;

  T(b c) {
    d(
        // c
        );
  }

  int z4_8;

  T(b c) {
    d()
    // c
    ;
  }

  int z4_9;

  T(b c) {
    d();
    // c
  }

  int z5_0;

  <
          // c
          T extends B>
      T c();

  int z5_1;

  <
          T
          // c
          extends B>
      T c();

  int z5_7;

  <T extends B> T c(
      // c
      );

  int z5_8;

  <T extends B> T c()
      // c
      ;

  int z6_0;

  class
  // c
  A<B> extends C implements D, E {
    int f;
  }

  int z6_2;

  class A<
          // c
          B>
      extends C implements D, E {
    int f;
  }

  int z6_4;

  class A<B>
      // c
      extends C implements D, E {
    int f;
  }

  int z6_6;

  class A<B> extends C
      // c
      implements D, E {
    int f;
  }

  int z6_7;

  class A<B> extends C
      implements
          // c
          D,
          E {
    int f;
  }

  int z6_8;

  class A<B> extends C
      implements D
          // c
          ,
          E {
    int f;
  }

  int z6_9;

  class A<B> extends C
      implements D,
          // c
          E {
    int f;
  }

  int z6_10;

  class A<B> extends C implements D, E
  // c
  {
    int f;
  }

  int z6_11;

  class A<B> extends C implements D, E {
    // c
    int f;
  }

  int z6_12;

  class A<B> extends C implements D, E {
    int
        // c
        f;
  }

  int z6_13;

  class A<B> extends C implements D, E {
    int f
        // c
        ;
  }

  int z6_14;

  class A<B> extends C implements D, E {
    int f;
    // c
  }

  int z7_1;

  enum A
  // c
  {
    B,
    C(d);
    int e;
  }

  int z7_2;

  enum A {
    // c
    B,
    C(d);
    int e;
  }

  int z7_3;

  enum A {
    B
    // c
    ,
    C(d);
    int e;
  }

  int z7_4;

  enum A {
    B,
    // c
    C(d);
    int e;
  }

  int z7_6;

  enum A {
    B,
    C(
        // c
        d);
    int e;
  }

  int z7_7;

  enum A {
    B,
    C(
        d
        // c
        );
    int e;
  }

  int z7_8;

  enum A {
    B,
    C(d)
    // c
    ;
    int e;
  }

  int z7_9;

  enum A {
    B,
    C(d);
    // c
    int e;
  }

  int z7_10;

  enum A {
    B,
    C(d);
    int
        // c
        e;
  }

  int z7_11;

  enum A {
    B,
    C(d);
    int e
        // c
        ;
  }

  int z7_12;

  enum A {
    B,
    C(d);
    int e;
    // c
  }

  int z8_0;

  record
  // c
  A(B c) {}

  int z8_2;

  record A(
      // c
      B c) {}

  int z8_3;

  record A(
      B
          // c
          c) {}

  int z8_4;

  record A(B c
      // c
      ) {}

  int z8_5;

  record A(B c)
  // c
  {}

  int z8_6;

  record A(B c) {
    // c
  }

  int z9_0;

  interface
  // c
  A {
    default void b() {}
  }

  int z9_1;

  interface A
  // c
  {
    default void b() {}
  }

  int z9_2;

  interface A {
    // c
    default void b() {}
  }

  int z9_3;

  interface A {
    default
    // c
    void b() {}
  }

  int z9_4;

  interface A {
    default void
        // c
        b() {}
  }

  int z9_5;

  interface A {
    default void b
        // c
        () {}
  }

  int z9_6;

  interface A {
    default void b(
        // c
        ) {}
  }

  int z9_8;

  interface A {
    default void b() {
      // c
    }
  }

  int z9_9;

  interface A {
    default void b() {}
    // c
  }

  int z10_0;
  final
  // c
  A b = c;
  int z10_1;
  final A
      // c
      b = c;
  int z10_2;
  final A b
      // c
      = c;
  int z10_3;
  final A b =
      // c
      c;
  int z10_4;
  final A b = c
      // c
      ;
}
