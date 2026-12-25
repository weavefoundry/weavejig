class T {
  void m0_0() {
    a //
        .b(c, d);
  }

  void m0_1() {
    a. //
        b(c, d);
  }

  void m0_2() {
    a.b //
        (c, d);
  }

  void m0_3() {
    a.b( //
        c, d);
  }

  void m0_4() {
    a.b(
        c //
        , d);
  }

  void m0_5() {
    a.b(
        c, //
        d);
  }

  void m0_6() {
    a.b(
        c, d //
        );
  }

  void m0_7() {
    a.b(c, d) //
    ;
  }

  void m1_0() {
    x //
        =
        y;
  }

  void m1_1() {
    x = //
        y;
  }

  void m1_2() {
    x = y //
    ;
  }

  void m2_0() {
    A //
        x = y;
  }

  void m2_1() {
    A x //
        = y;
  }

  void m2_2() {
    A x = //
        y;
  }

  void m2_3() {
    A x = y //
        ;
  }

  void m3_0() {
    x //
        =
        a -> b;
  }

  void m3_1() {
    x = //
        a -> b;
  }

  void m3_2() {
    x =
        a //
        -> b;
  }

  void m3_3() {
    x =
        a -> //
        b;
  }

  void m3_4() {
    x = a -> b //
    ;
  }

  void m4_0() {
    x //
        =
        a -> {
          b();
        };
  }

  void m4_1() {
    x = //
        a -> {
          b();
        };
  }

  void m4_2() {
    x =
        a //
        -> {
          b();
        };
  }

  void m4_3() {
    x =
        a -> //
        {
          b();
        };
  }

  void m4_4() {
    x =
        a -> { //
          b();
        };
  }

  void m4_5() {
    x =
        a -> {
          b //
              ();
        };
  }

  void m4_6() {
    x =
        a -> {
          b( //
              );
        };
  }

  void m4_7() {
    x =
        a -> {
          b() //
          ;
        };
  }

  void m4_8() {
    x =
        a -> {
          b(); //
        };
  }

  void m4_9() {
    x =
        a -> {
          b();
        } //
    ;
  }

  void m5_0() {
    foo //
        (a -> b);
  }

  void m5_1() {
    foo( //
        a -> b);
  }

  void m5_2() {
    foo(
        a //
        -> b);
  }

  void m5_3() {
    foo(
        a -> //
        b);
  }

  void m5_4() {
    foo(
        a -> b //
        );
  }

  void m5_5() {
    foo(a -> b) //
    ;
  }

  void m6_0() {
    foo //
        (a -> b, c);
  }

  void m6_1() {
    foo( //
        a -> b, c);
  }

  void m6_2() {
    foo(
        a //
        -> b,
        c);
  }

  void m6_3() {
    foo(
        a -> //
        b,
        c);
  }

  void m6_4() {
    foo(
        a -> b //
        , c);
  }

  void m6_5() {
    foo(
        a -> b, //
        c);
  }

  void m6_6() {
    foo(
        a -> b, c //
        );
  }

  void m6_7() {
    foo(a -> b, c) //
    ;
  }

  void m7_1() {
    foo( //
        a -> {
          b();
        });
  }

  void m7_2() {
    foo(
        a //
        -> {
          b();
        });
  }

  void m7_3() {
    foo(
        a -> //
        {
          b();
        });
  }

  void m7_4() {
    foo(a -> { //
      b();
    });
  }

  void m7_5() {
    foo(a -> {
      b //
          ();
    });
  }

  void m7_6() {
    foo(a -> {
      b( //
          );
    });
  }

  void m7_7() {
    foo(a -> {
      b() //
      ;
    });
  }

  void m7_8() {
    foo(a -> {
      b(); //
    });
  }

  void m7_9() {
    foo(
        a -> {
          b();
        } //
        );
  }

  void m7_10() {
    foo(a -> {
      b();
    }) //
    ;
  }

  void m8_0() {
    foo //
        (
        c,
        a -> {
          b();
        });
  }

  void m8_1() {
    foo( //
        c,
        a -> {
          b();
        });
  }

  void m8_2() {
    foo(
        c //
        ,
        a -> {
          b();
        });
  }

  void m8_3() {
    foo(
        c, //
        a -> {
          b();
        });
  }

  void m8_4() {
    foo(
        c,
        a //
        -> {
          b();
        });
  }

  void m8_5() {
    foo(
        c,
        a -> //
        {
          b();
        });
  }

  void m8_6() {
    foo(
        c,
        a -> { //
          b();
        });
  }

  void m8_7() {
    foo(
        c,
        a -> {
          b //
              ();
        });
  }

  void m8_8() {
    foo(
        c,
        a -> {
          b( //
              );
        });
  }

  void m8_9() {
    foo(
        c,
        a -> {
          b() //
          ;
        });
  }

  void m8_10() {
    foo(
        c,
        a -> {
          b(); //
        });
  }

  void m8_11() {
    foo(
        c,
        a -> {
          b();
        } //
        );
  }

  void m8_12() {
    foo(
        c,
        a -> {
          b();
        }) //
    ;
  }

  void m9_0() {
    x //
        =
        a + b + c;
  }

  void m9_1() {
    x = //
        a + b + c;
  }

  void m9_2() {
    x =
        a //
            + b + c;
  }

  void m9_3() {
    x =
        a + //
            b + c;
  }

  void m9_4() {
    x =
        a + b //
            + c;
  }

  void m9_5() {
    x =
        a + b + //
            c;
  }

  void m9_6() {
    x = a + b + c //
    ;
  }

  void m10_0() {
    return //
    a;
  }

  void m10_1() {
    return a //
    ;
  }

  void m11_0() {
    return //
    a.b().c();
  }

  void m11_1() {
    return a //
        .b()
        .c();
  }

  void m11_2() {
    return a. //
        b()
        .c();
  }

  void m11_3() {
    return a.b //
        ()
        .c();
  }

  void m11_4() {
    return a.b( //
            )
        .c();
  }

  void m11_5() {
    return a.b() //
        .c();
  }

  void m11_6() {
    return a.b()
        . //
        c();
  }

  void m11_7() {
    return a.b()
        .c //
        ();
  }

  void m11_8() {
    return a.b()
        .c( //
            );
  }

  void m11_9() {
    return a.b().c() //
    ;
  }

  void m12_0() {
    if //
    (a) {
      b();
    } else {
      c();
    }
  }

  void m12_1() {
    if ( //
    a) {
      b();
    } else {
      c();
    }
  }

  void m12_2() {
    if (a //
    ) {
      b();
    } else {
      c();
    }
  }

  void m12_3() {
    if (a) //
    {
      b();
    } else {
      c();
    }
  }

  void m12_4() {
    if (a) { //
      b();
    } else {
      c();
    }
  }

  void m12_5() {
    if (a) {
      b //
          ();
    } else {
      c();
    }
  }

  void m12_6() {
    if (a) {
      b( //
          );
    } else {
      c();
    }
  }

  void m12_7() {
    if (a) {
      b() //
      ;
    } else {
      c();
    }
  }

  void m12_8() {
    if (a) {
      b(); //
    } else {
      c();
    }
  }

  void m12_9() {
    if (a) {
      b();
    } //
    else {
      c();
    }
  }

  void m12_10() {
    if (a) {
      b();
    } else //
    {
      c();
    }
  }

  void m12_11() {
    if (a) {
      b();
    } else { //
      c();
    }
  }

  void m12_12() {
    if (a) {
      b();
    } else {
      c //
          ();
    }
  }

  void m12_13() {
    if (a) {
      b();
    } else {
      c( //
          );
    }
  }

  void m12_14() {
    if (a) {
      b();
    } else {
      c() //
      ;
    }
  }

  void m12_15() {
    if (a) {
      b();
    } else {
      c(); //
    }
  }

  void m13_0() {
    for //
    (int i = 0; i < 1; i++) {
      a();
    }
  }

  void m13_1() {
    for ( //
    int i = 0; i < 1; i++) {
      a();
    }
  }

  void m13_2() {
    for (int //
            i = 0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_3() {
    for (int i //
            = 0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_4() {
    for (int i = //
            0;
        i < 1;
        i++) {
      a();
    }
  }

  void m13_6() {
    for (int i = 0; //
        i < 1;
        i++) {
      a();
    }
  }

  void m13_7() {
    for (int i = 0;
        i //
            < 1;
        i++) {
      a();
    }
  }

  void m13_8() {
    for (int i = 0;
        i < //
            1;
        i++) {
      a();
    }
  }

  void m13_9() {
    for (int i = 0;
        i < 1 //
        ;
        i++) {
      a();
    }
  }

  void m13_10() {
    for (int i = 0;
        i < 1; //
        i++) {
      a();
    }
  }

  void m13_11() {
    for (int i = 0;
        i < 1;
        i //
        ++) {
      a();
    }
  }

  void m13_12() {
    for (int i = 0; i < 1; i++ //
    ) {
      a();
    }
  }

  void m13_13() {
    for (int i = 0; i < 1; i++) //
    {
      a();
    }
  }

  void m13_14() {
    for (int i = 0; i < 1; i++) { //
      a();
    }
  }

  void m13_15() {
    for (int i = 0; i < 1; i++) {
      a //
          ();
    }
  }

  void m13_16() {
    for (int i = 0; i < 1; i++) {
      a( //
          );
    }
  }

  void m13_17() {
    for (int i = 0; i < 1; i++) {
      a() //
      ;
    }
  }

  void m13_18() {
    for (int i = 0; i < 1; i++) {
      a(); //
    }
  }

  void m14_0() {
    for //
    (A a : b) {
      c();
    }
  }

  void m14_1() {
    for ( //
    A a : b) {
      c();
    }
  }

  void m14_2() {
    for (A //
        a : b) {
      c();
    }
  }

  void m14_3() {
    for (A a //
        : b) {
      c();
    }
  }

  void m14_4() {
    for (A a : //
        b) {
      c();
    }
  }

  void m14_5() {
    for (A a : b //
    ) {
      c();
    }
  }

  void m14_6() {
    for (A a : b) //
    {
      c();
    }
  }

  void m14_7() {
    for (A a : b) { //
      c();
    }
  }

  void m14_8() {
    for (A a : b) {
      c //
          ();
    }
  }

  void m14_9() {
    for (A a : b) {
      c( //
          );
    }
  }

  void m14_10() {
    for (A a : b) {
      c() //
      ;
    }
  }

  void m14_11() {
    for (A a : b) {
      c(); //
    }
  }

  void m15_0() {
    while //
    (a) {
      b();
    }
  }

  void m15_1() {
    while ( //
    a) {
      b();
    }
  }

  void m15_2() {
    while (a //
    ) {
      b();
    }
  }

  void m15_3() {
    while (a) //
    {
      b();
    }
  }

  void m15_4() {
    while (a) { //
      b();
    }
  }

  void m15_5() {
    while (a) {
      b //
          ();
    }
  }

  void m15_6() {
    while (a) {
      b( //
          );
    }
  }

  void m15_7() {
    while (a) {
      b() //
      ;
    }
  }

  void m15_8() {
    while (a) {
      b(); //
    }
  }

  void m16_0() {
    x //
        =
        a ? b : c;
  }

  void m16_1() {
    x = //
        a ? b : c;
  }

  void m16_2() {
    x =
        a //
            ? b
            : c;
  }

  void m16_3() {
    x =
        a
            ? //
            b
            : c;
  }

  void m16_4() {
    x =
        a
            ? b //
            : c;
  }

  void m16_5() {
    x =
        a
            ? b
            : //
            c;
  }

  void m16_6() {
    x = a ? b : c //
    ;
  }

  void m17_0() {
    new //
    A(b);
  }

  void m17_1() {
    new A //
    (b);
  }

  void m17_2() {
    new A( //
        b);
  }

  void m17_3() {
    new A(
        b //
        );
  }

  void m17_4() {
    new A(b) //
    ;
  }

  void m18_0() {
    x //
        =
        new A<B>() {
          int c;
        };
  }

  void m18_1() {
    x = //
        new A<B>() {
          int c;
        };
  }

  void m18_2() {
    x =
        new //
        A<B>() {
          int c;
        };
  }

  void m18_5() {
    x =
        new A<B //
        >() {
          int c;
        };
  }

  void m18_6() {
    x =
        new A<B> //
        () {
          int c;
        };
  }

  void m18_7() {
    x =
        new A<B>( //
            ) {
          int c;
        };
  }

  void m18_8() {
    x =
        new A<B>() //
        {
          int c;
        };
  }

  void m18_9() {
    x =
        new A<B>() { //
          int c;
        };
  }

  void m18_10() {
    x =
        new A<B>() {
          int //
              c;
        };
  }

  void m18_11() {
    x =
        new A<B>() {
          int c //
              ;
        };
  }

  void m18_12() {
    x =
        new A<B>() {
          int c; //
        };
  }

  void m18_13() {
    x =
        new A<B>() {
          int c;
        } //
    ;
  }

  void m19_0() {
    throw //
    a;
  }

  void m19_1() {
    throw a //
    ;
  }

  void m20_0() {
    x //
        =
        (A) b;
  }

  void m20_1() {
    x = //
        (A) b;
  }

  void m20_2() {
    x =
        ( //
            A)
            b;
  }

  void m20_3() {
    x =
        (A //
            )
            b;
  }

  void m20_4() {
    x =
        (A) //
            b;
  }

  void m20_5() {
    x = (A) b //
    ;
  }

  void m21_0() {
    x //
        =
        a instanceof B;
  }

  void m21_1() {
    x = //
        a instanceof B;
  }

  void m21_2() {
    x =
        a //
            instanceof B;
  }

  void m21_3() {
    x =
        a
            instanceof //
            B;
  }

  void m21_4() {
    x = a instanceof B //
    ;
  }

  void m22_0() {
    int //
        []
        x = {1, 2};
  }

  void m22_2() {
    int[] //
        x = {1, 2};
  }

  void m22_3() {
    int[] x //
        = {1, 2};
  }

  void m22_4() {
    int[] x = //
        {1, 2};
  }

  void m22_5() {
    int[] x = { //
      1, 2
    };
  }

  void m22_6() {
    int[] x = {
      1 //
      , 2
    };
  }

  void m22_7() {
    int[] x = {
      1, //
      2
    };
  }

  void m22_8() {
    int[] x = {
      1, 2 //
    };
  }

  void m22_9() {
    int[] x = {1, 2} //
        ;
  }

  void m23_0() {
    x //
        =
        a[b];
  }

  void m23_1() {
    x = //
        a[b];
  }

  void m23_2() {
    x =
        a //
            [b];
  }

  void m23_3() {
    x =
        a[ //
            b];
  }

  void m23_4() {
    x =
        a[b //
            ];
  }

  void m23_5() {
    x = a[b] //
    ;
  }

  void m24_0() {
    do //
    {
      a();
    } while (b);
  }

  void m24_1() {
    do { //
      a();
    } while (b);
  }

  void m24_2() {
    do {
      a //
          ();
    } while (b);
  }

  void m24_3() {
    do {
      a( //
          );
    } while (b);
  }

  void m24_4() {
    do {
      a() //
      ;
    } while (b);
  }

  void m24_5() {
    do {
      a(); //
    } while (b);
  }

  void m24_6() {
    do {
      a();
    } //
    while (b);
  }

  void m24_7() {
    do {
      a();
    } while //
    (b);
  }

  void m24_8() {
    do {
      a();
    } while ( //
    b);
  }

  void m24_9() {
    do {
      a();
    } while (b //
    );
  }

  void m24_10() {
    do {
      a();
    } while (b) //
    ;
  }

  void m25_0() {
    switch //
    (a) {
      case B:
        c();
    }
  }

  void m25_1() {
    switch ( //
    a) {
      case B:
        c();
    }
  }

  void m25_2() {
    switch (a //
    ) {
      case B:
        c();
    }
  }

  void m25_3() {
    switch (a) //
    {
      case B:
        c();
    }
  }

  void m25_4() {
    switch (a) { //
      case B:
        c();
    }
  }

  void m25_5() {
    switch (a) {
      case //
      B:
        c();
    }
  }

  void m25_6() {
    switch (a) {
      case B //
      :
        c();
    }
  }

  void m25_7() {
    switch (a) {
      case B: //
        c();
    }
  }

  void m25_8() {
    switch (a) {
      case B:
        c //
            ();
    }
  }

  void m25_9() {
    switch (a) {
      case B:
        c( //
            );
    }
  }

  void m25_10() {
    switch (a) {
      case B:
        c() //
        ;
    }
  }

  void m25_11() {
    switch (a) {
      case B:
        c(); //
    }
  }

  void m26_0() {
    x //
        =
        switch (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_1() {
    x = //
        switch (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_2() {
    x =
        switch //
        (a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_3() {
    x =
        switch ( //
        a) {
          case B -> c();
          default -> d;
        };
  }

  void m26_4() {
    x =
        switch (a //
        ) {
          case B -> c();
          default -> d;
        };
  }

  void m26_5() {
    x =
        switch (a) //
        {
          case B -> c();
          default -> d;
        };
  }

  void m26_6() {
    x =
        switch (a) { //
          case B -> c();
          default -> d;
        };
  }

  void m26_7() {
    x =
        switch (a) {
          case //
              B ->
              c();
          default -> d;
        };
  }

  void m26_8() {
    x =
        switch (a) {
          case B //
              ->
              c();
          default -> d;
        };
  }

  void m26_9() {
    x =
        switch (a) {
          case B -> //
              c();
          default -> d;
        };
  }

  void m26_10() {
    x =
        switch (a) {
          case B ->
              c //
                  ();
          default -> d;
        };
  }

  void m26_11() {
    x =
        switch (a) {
          case B ->
              c( //
                  );
          default -> d;
        };
  }

  void m26_12() {
    x =
        switch (a) {
          case B -> c() //
          ;
          default -> d;
        };
  }

  void m26_13() {
    x =
        switch (a) {
          case B -> c(); //
          default -> d;
        };
  }

  void m26_14() {
    x =
        switch (a) {
          case B -> c();
          default //
              ->
              d;
        };
  }

  void m26_15() {
    x =
        switch (a) {
          case B -> c();
          default -> //
              d;
        };
  }

  void m26_16() {
    x =
        switch (a) {
          case B -> c();
          default -> d //
          ;
        };
  }

  void m26_17() {
    x =
        switch (a) {
          case B -> c();
          default -> d; //
        };
  }

  void m26_18() {
    x =
        switch (a) {
          case B -> c();
          default -> d;
        } //
    ;
  }

  void m27_0() {
    try //
    (A a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_1() {
    try ( //
    A a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_2() {
    try (A //
        a = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_3() {
    try (A a //
        = b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_4() {
    try (A a = //
        b) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_5() {
    try (A a = b //
    ) {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_6() {
    try (A a = b) //
    {
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_7() {
    try (A a = b) { //
      c();
    } catch (D | E e) {
      f();
    }
  }

  void m27_8() {
    try (A a = b) {
      c //
          ();
    } catch (D | E e) {
      f();
    }
  }

  void m27_9() {
    try (A a = b) {
      c( //
          );
    } catch (D | E e) {
      f();
    }
  }

  void m27_10() {
    try (A a = b) {
      c() //
      ;
    } catch (D | E e) {
      f();
    }
  }

  void m27_11() {
    try (A a = b) {
      c(); //
    } catch (D | E e) {
      f();
    }
  }

  void m27_12() {
    try (A a = b) {
      c();
    } //
    catch (D | E e) {
      f();
    }
  }

  void m27_13() {
    try (A a = b) {
      c();
    } catch //
    (D | E e) {
      f();
    }
  }

  void m27_14() {
    try (A a = b) {
      c();
    } catch ( //
    D | E e) {
      f();
    }
  }

  void m27_15() {
    try (A a = b) {
      c();
    } catch (D //
        | E e) {
      f();
    }
  }

  void m27_16() {
    try (A a = b) {
      c();
    } catch (D
        | //
        E e) {
      f();
    }
  }

  void m27_18() {
    try (A a = b) {
      c();
    } catch (D | E e //
    ) {
      f();
    }
  }

  void m27_19() {
    try (A a = b) {
      c();
    } catch (D | E e) //
    {
      f();
    }
  }

  void m27_20() {
    try (A a = b) {
      c();
    } catch (D | E e) { //
      f();
    }
  }

  void m27_21() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f //
          ();
    }
  }

  void m27_22() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f( //
          );
    }
  }

  void m27_23() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f() //
      ;
    }
  }

  void m27_24() {
    try (A a = b) {
      c();
    } catch (D | E e) {
      f(); //
    }
  }

  void m28_0() {
    assert //
    a : b;
  }

  void m28_1() {
    assert a //
        : b;
  }

  void m28_2() {
    assert a
        : //
        b;
  }

  void m28_3() {
    assert a : b //
    ;
  }

  void m29_0() {
    a //
        .b()
        .c()
        .d();
  }

  void m29_1() {
    a. //
        b()
        .c()
        .d();
  }

  void m29_2() {
    a.b //
        ()
        .c()
        .d();
  }

  void m29_3() {
    a.b( //
            )
        .c()
        .d();
  }

  void m29_4() {
    a.b() //
        .c()
        .d();
  }

  void m29_5() {
    a.b()
        . //
        c()
        .d();
  }

  void m29_6() {
    a.b()
        .c //
        ()
        .d();
  }

  void m29_7() {
    a.b()
        .c( //
            )
        .d();
  }

  void m29_8() {
    a.b()
        .c() //
        .d();
  }

  void m29_9() {
    a.b()
        .c()
        . //
        d();
  }

  void m29_10() {
    a.b()
        .c()
        .d //
        ();
  }

  void m29_11() {
    a.b()
        .c()
        .d( //
            );
  }

  void m29_12() {
    a.b().c().d() //
    ;
  }

  void m30_0() {
    final //
    A<B, C> x = y;
  }

  void m30_3() {
    final A<
            B //
            ,
            C>
        x = y;
  }

  void m30_4() {
    final A<
            B, //
            C>
        x = y;
  }

  void m30_5() {
    final A<B, C //
        >
        x = y;
  }

  void m30_6() {
    final A<B, C> //
        x = y;
  }

  void m30_7() {
    final A<B, C> x //
        = y;
  }

  void m30_8() {
    final A<B, C> x = //
        y;
  }

  void m30_9() {
    final A<B, C> x = y //
        ;
  }

  void m31_0() {
    synchronized //
    (a) {
      b();
    }
  }

  void m31_1() {
    synchronized ( //
    a) {
      b();
    }
  }

  void m31_2() {
    synchronized (a //
    ) {
      b();
    }
  }

  void m31_3() {
    synchronized (a) //
    {
      b();
    }
  }

  void m31_4() {
    synchronized (a) { //
      b();
    }
  }

  void m31_5() {
    synchronized (a) {
      b //
          ();
    }
  }

  void m31_6() {
    synchronized (a) {
      b( //
          );
    }
  }

  void m31_7() {
    synchronized (a) {
      b() //
      ;
    }
  }

  void m31_8() {
    synchronized (a) {
      b(); //
    }
  }

  void m32_0() {
    a //
        .<B>c(d);
  }

  void m32_1() {
    a. //
        <B>c(d);
  }

  void m32_4() {
    a
        .<B> //
            c(d);
  }

  void m32_5() {
    a.<B>c //
        (d);
  }

  void m32_6() {
    a.<B>c( //
        d);
  }

  void m32_7() {
    a.<B>c(
        d //
        );
  }

  void m32_8() {
    a.<B>c(d) //
    ;
  }

  void m33_0() {
    x //
        +=
        a && b || !c;
  }

  void m33_1() {
    x += //
        a && b || !c;
  }

  void m33_2() {
    x +=
        a //
                && b
            || !c;
  }

  void m33_3() {
    x +=
        a && //
                b
            || !c;
  }

  void m33_4() {
    x +=
        a && b //
            || !c;
  }

  void m33_5() {
    x +=
        a && b || //
            !c;
  }

  void m33_7() {
    x += a && b || !c //
    ;
  }

  void m34_0() {
    foo //
        (a, (B) c)
        .d(e);
  }

  void m34_1() {
    foo( //
            a, (B) c)
        .d(e);
  }

  void m34_2() {
    foo(
            a //
            , (B) c)
        .d(e);
  }

  void m34_3() {
    foo(
            a, //
            (B) c)
        .d(e);
  }

  void m34_4() {
    foo(
            a,
            ( //
                B)
                c)
        .d(e);
  }

  void m34_5() {
    foo(
            a,
            (B //
                )
                c)
        .d(e);
  }

  void m34_6() {
    foo(
            a,
            (B) //
                c)
        .d(e);
  }

  void m34_7() {
    foo(
            a, (B) c //
            )
        .d(e);
  }

  void m34_8() {
    foo(a, (B) c) //
        .d(e);
  }

  void m34_9() {
    foo(a, (B) c)
        . //
        d(e);
  }

  void m34_10() {
    foo(a, (B) c)
        .d //
        (e);
  }

  void m34_11() {
    foo(a, (B) c)
        .d( //
            e);
  }

  void m34_12() {
    foo(a, (B) c)
        .d(
            e //
            );
  }

  void m34_13() {
    foo(a, (B) c).d(e) //
    ;
  }

  void m35_0() {
    x //
        =
        new int[] {a};
  }

  void m35_1() {
    x = //
        new int[] {a};
  }

  void m35_2() {
    x =
        new //
            int[] {a};
  }

  void m35_3() {
    x =
        new int //
            [] {a};
  }

  void m35_4() {
    x =
        new int[ //
            ] {a};
  }

  void m35_6() {
    x =
        new int[] { //
          a
        };
  }

  void m35_7() {
    x =
        new int[] {
          a //
        };
  }

  void m35_8() {
    x = new int[] {a} //
    ;
  }

  void m36_0() {
    x //
        =
        new A[b];
  }

  void m36_1() {
    x = //
        new A[b];
  }

  void m36_2() {
    x =
        new //
            A[b];
  }

  void m36_3() {
    x =
        new A //
            [b];
  }

  void m36_4() {
    x =
        new A[ //
            b];
  }

  void m36_5() {
    x =
        new A[b //
            ];
  }

  void m36_6() {
    x = new A[b] //
    ;
  }

  void m37_1() {
    break a //
    ;
  }

  void m38_2() {
    this.a //
        =
        b;
  }

  void m38_3() {
    this.a = //
        b;
  }

  void m38_4() {
    this.a = b //
    ;
  }

  void m39_0() {
    x //
        =
        a::b;
  }

  void m39_1() {
    x = //
        a::b;
  }

  void m39_2() {
    x =
        a //
            ::b;
  }

  void m39_3() {
    x =
        a
            :: //
            b;
  }

  void m39_4() {
    x = a::b //
    ;
  }

  int z0_0;

  void //
      a(B c, D d) throws E, F {
    g();
  }

  int z0_1;

  void a //
      (B c, D d) throws E, F {
    g();
  }

  int z0_2;

  void a( //
      B c, D d) throws E, F {
    g();
  }

  int z0_3;

  void a(
      B //
          c,
      D d)
      throws E, F {
    g();
  }

  int z0_4;

  void a(
      B c //
          ,
      D d)
      throws E, F {
    g();
  }

  int z0_5;

  void a(
      B c, //
      D d)
      throws E, F {
    g();
  }

  int z0_6;

  void a(
      B c,
      D //
          d)
      throws E, F {
    g();
  }

  int z0_7;

  void a(B c, D d //
      ) throws E, F {
    g();
  }

  int z0_8;

  void a(B c, D d) //
      throws E, F {
    g();
  }

  int z0_10;

  void a(B c, D d)
      throws E //
          ,
          F {
    g();
  }

  int z0_11;

  void a(B c, D d)
      throws E, //
          F {
    g();
  }

  int z0_12;

  void a(B c, D d) throws E, F //
      {
    g();
  }

  int z0_13;

  void a(B c, D d) throws E, F { //
    g();
  }

  int z0_14;

  void a(B c, D d) throws E, F {
    g //
        ();
  }

  int z0_15;

  void a(B c, D d) throws E, F {
    g( //
        );
  }

  int z0_16;

  void a(B c, D d) throws E, F {
    g() //
    ;
  }

  int z0_17;

  void a(B c, D d) throws E, F {
    g(); //
  }

  int z1_0;

  @ //
  A
  void b();

  int z1_1;

  @A //
  void b();

  int z1_2;

  @A
  void //
      b();

  int z1_3;

  @A
  void b //
      ();

  int z1_4;

  @A
  void b( //
      );

  int z1_5;

  @A
  void b() //
      ;

  int z2_0;

  @ //
  A(b = c)
  int d = e;

  int z2_1;

  @A //
  (b = c)
  int d = e;

  int z2_2;

  @A( //
      b = c)
  int d = e;

  int z2_3;

  @A(
      b //
          =
          c)
  int d = e;

  int z2_4;

  @A(
      b = //
          c)
  int d = e;

  int z2_5;

  @A(
      b = c //
      )
  int d = e;

  int z2_6;

  @A(b = c) //
  int d = e;

  int z2_7;

  @A(b = c)
  int //
      d = e;

  int z2_8;

  @A(b = c)
  int d //
      = e;

  int z2_9;

  @A(b = c)
  int d = //
      e;

  int z2_10;

  @A(b = c)
  int d = e //
      ;

  int z3_0;
  int //
      a,
      b = c;
  int z3_1;
  int a //
      ,
      b = c;
  int z3_2;
  int a, //
      b = c;
  int z3_3;
  int a,
      b //
      = c;
  int z3_4;
  int a,
      b = //
      c;
  int z4_0;

  T //
      (b c) {
    d();
  }

  int z4_1;

  T( //
      b c) {
    d();
  }

  int z4_2;

  T(
      b //
          c) {
    d();
  }

  int z4_3;

  T(b c //
      ) {
    d();
  }

  int z4_4;

  T(b c) //
      {
    d();
  }

  int z4_5;

  T(b c) { //
    d();
  }

  int z4_6;

  T(b c) {
    d //
        ();
  }

  int z4_7;

  T(b c) {
    d( //
        );
  }

  int z4_8;

  T(b c) {
    d() //
    ;
  }

  int z4_9;

  T(b c) {
    d(); //
  }

  int z5_1;

  <
          T //
          extends B>
      T c();

  int z5_2;

  <
          T extends //
          B>
      T c();

  int z5_4;

  <T extends B> //
      T c();

  int z5_5;

  <T extends B>
      T //
          c();

  int z5_7;

  <T extends B> T c( //
      );

  int z5_8;

  <T extends B> T c() //
      ;

  int z6_0;

  class //
  A<B> extends C implements D, E {
    int f;
  }

  int z6_1;

  class A //
  <B> extends C implements D, E {
    int f;
  }

  int z6_4;

  class A<B> //
      extends C implements D, E {
    int f;
  }

  int z6_6;

  class A<B> extends C //
      implements D, E {
    int f;
  }

  int z6_8;

  class A<B> extends C
      implements D //
          ,
          E {
    int f;
  }

  int z6_9;

  class A<B> extends C
      implements D, //
          E {
    int f;
  }

  int z6_10;

  class A<B> extends C implements D, E //
  {
    int f;
  }

  int z6_11;

  class A<B> extends C implements D, E { //
    int f;
  }

  int z6_12;

  class A<B> extends C implements D, E {
    int //
        f;
  }

  int z6_13;

  class A<B> extends C implements D, E {
    int f //
        ;
  }

  int z6_14;

  class A<B> extends C implements D, E {
    int f; //
  }

  int z7_1;

  enum A //
  {
    B,
    C(d);
    int e;
  }

  int z7_2;

  enum A { //
    B,
    C(d);
    int e;
  }

  int z7_3;

  enum A {
    B //
    ,
    C(d);
    int e;
  }

  int z7_4;

  enum A {
    B, //
    C(d);
    int e;
  }

  int z7_5;

  enum A {
    B,
    C //
    (d);
    int e;
  }

  int z7_6;

  enum A {
    B,
    C( //
        d);
    int e;
  }

  int z7_7;

  enum A {
    B,
    C(
        d //
        );
    int e;
  }

  int z7_9;

  enum A {
    B,
    C(d); //
    int e;
  }

  int z7_10;

  enum A {
    B,
    C(d);
    int //
        e;
  }

  int z7_11;

  enum A {
    B,
    C(d);
    int e //
        ;
  }

  int z7_12;

  enum A {
    B,
    C(d);
    int e; //
  }

  int z8_0;

  record //
  A(B c) {}

  int z8_1;

  record A //
  (B c) {}

  int z8_2;

  record A( //
      B c) {}

  int z8_3;

  record A(
      B //
          c) {}

  int z8_4;

  record A(B c //
      ) {}

  int z8_5;

  record A(B c) //
  {}

  int z8_6;

  record A(B c) { //
  }

  int z9_0;

  interface //
  A {
    default void b() {}
  }

  int z9_2;

  interface A { //
    default void b() {}
  }

  int z9_3;

  interface A {
    default //
    void b() {}
  }

  int z9_4;

  interface A {
    default void //
        b() {}
  }

  int z9_5;

  interface A {
    default void b //
        () {}
  }

  int z9_6;

  interface A {
    default void b( //
        ) {}
  }

  int z9_7;

  interface A {
    default void b() //
        {}
  }

  int z9_8;

  interface A {
    default void b() { //
    }
  }

  int z9_9;

  interface A {
    default void b() {} //
  }

  int z10_0;
  final //
  A b = c;
  int z10_1;
  final A //
      b = c;
  int z10_2;
  final A b //
      = c;
  int z10_3;
  final A b = //
      c;
  int z10_4;
  final A b = c //
      ;
}
