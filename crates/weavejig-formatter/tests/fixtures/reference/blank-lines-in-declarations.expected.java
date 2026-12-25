class A {
  int a;

  void f() {

    a();
  }

  void f() throws A {

    a();
  }

  void f() throws A {

    a();
  }

  void f() throws A {

    a();
  }

  void f() throws A {

    a();
  }

  void f() throws A, B {

    a();
  }

  void f() throws A, B {

    a();
  }

  void f() {

    a();
  }

  void f(int a) {

    a();
  }

  void f(int a) {

    a();
  }

  void f(int a, int b) {

    a();
  }

  void f(int a, int b) {

    a();
  }

  void f(int a) {
    a();
  }

  void f(int a) {

    a();
  }

  public void f(int a) {
    a();
  }

  void f() {
    if (a) {
      a();
    }
    if (a) {
      a();
    }
    if (a) {
      a();
    }
    while (a) {
      a();
    }
    for (; ; ) {

      a();
    }
    for (int a : b) {

      a();
    }
    try {
      a();
    } catch (A a) {

      a();
    } finally {
      a();
    }
    do {
      a();
    } while (a);
    switch (a) {
      case 1:
    }
    synchronized (a) {
      a();
    }
    if (a) {
      a();
    } else {
      a();
    }
    if (a) a();
    else a();
    if (a) a(b);
    else a();
    if (a) a(b, c);
    else a();
    if (a) a = a(b);

    a();
    new A() {
      int a;
    };
    x =
        () -> {
          a();
        };
    x:
    a();
    {
      a();
    }
  }
}

class A extends B {

  int a;
}

class A extends B {
  int a;
}

class A extends B {

  int a;
}

class A extends B implements C, D {

  int a;
}

interface A {
  int a = 2;
}

enum A {
  B,
  C
}

@interface A {

  int a = 1;
}

record A(int a) {

  int a() {
    a();
  }
}
