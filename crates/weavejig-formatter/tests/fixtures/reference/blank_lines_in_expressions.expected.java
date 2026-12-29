class T {
  void m0() {
    while (a) {}
    z0();
  }

  void m1() {
    while (a && b) {}

    z1();
  }

  void m2() {
    while (!this.a() && this.b()) {}

    z2();
  }

  void m3() {
    if (a && b) {}

    z3();
  }

  void m4() {
    if (a.b()) {}

    z4();
  }

  void m5() {
    x = new A() {};

    z5();
  }

  void m6() {
    A x = new A() {};

    z6();
  }

  void m7() {
    foo(new A() {});

    z7();
  }

  void m8() {
    foo(a);

    z8();
  }

  void m9() {
    foo(a, b);

    z9();
  }

  void m10() {
    foo(a);
    z10();
  }

  void m11() {
    x = a + b;

    z11();
  }

  void m12() {
    x = a;
    z12();
  }

  void m13() {
    x = a;
    z13();
  }

  void m14() {
    a.b().c();
    z14();
  }

  void m15() {
    a();
    z15();
  }

  void m16() {
    a.b();

    z16();
  }

  void m17() {
    foo(() -> a);

    z17();
  }

  void m18() {
    foo(bar(a));

    z18();
  }

  void m19() {
    foo(bar(a), b);

    z19();
  }

  void m20() {
    foo(
        a,
        bar(a),
        () -> {
          b();
        });
    z20();
  }

  void m21() {
    foo(
        bar(a),
        () -> {
          b();
          c();
        });
    z21();
  }

  void m22() {
    int[] x = {1, 2};

    z22();
  }

  void m23() {
    int[] x = {1, 2};

    z23();
  }

  void m24() {
    int[] x = {1, 2};

    z24();
  }

  void m25() {
    int[] x = {};

    z25();
  }

  void m26() {
    for (int i = 0; i < 1; i++) {

      a();
    }
    z26();
  }

  void m27() {
    if (a) {
      b();
    }
    z27();
  }

  void m28() {
    if (a) {
      b();
    }
    z28();
  }

  void m29() {
    if (a) {
      b();
    } else {
      c();
    }
    z29();
  }

  void m30() {
    while (a) {
      b();
    }
    z30();
  }

  void m31() {
    do {
      a();
    } while (a);
    z31();
  }

  void m32() {
    synchronized (a) {
    }
    z32();
  }

  void m33() {
    label:
    a();
    z33();
  }

  void m34() {
    {
    }
    z34();
  }

  void m35() {
    switch (a) {
    }
    z35();
  }

  void m36() {
    class X {}
    z36();
  }

  void m37() {
    class X {
      int a;
    }
    z37();
  }

  void m38() {
    int a;
    z38();
  }

  void m39() {
    int a, b;

    z39();
  }

  void m40() {
    assert a : b;
    z40();
  }

  void m41() {
    x = a ? b : c;

    z41();
  }

  void m42() {
    foo(a) // c
    ;
    z42();
  }

  void m43() {
    while (a)
      ;

    z43();
  }

  void m44() {
    for (; ; )
      ;
    z44();
  }

  void m45() {
    x = (A) b;

    z45();
  }

  void m46() {
    x =
        a -> {
          b();
        };
    z46();
  }

  void m47() {
    foo();
    z47();
  }

  void m48() {
    foo(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccc);
    z48();
  }

  void a() {
    b();
  }

  void a(int b) {

    b();
  }

  void a() {

    b();
  }

  void a() throws A {

    b();
  }

  void a();

  @A
  void a();

  @A(a = b)
  void c();

  @A

  /** x */
  void d();

  int a;

  int b = 1;

  int c;
}

class A extends B {
  int a;
}

class A {
  int a;
}

class A {}

class A {}

enum A {
  B;
}

enum A {
  B
}

enum A {
  B;
}

enum A {
  B,
  C;
}

@A
class E {}
