class A {
  A[] a = new A[] { // a
      };

  void f() {
    A[] a = new A[] { // a
        };
    a =
        new A[] { // a
        };
    f(
        new A[] { // a
        });
    return new A[] { // a
    };
  }

  void g() {
    A a = new A() { // a
        };
    a =
        new A() { // a
        };
    f(
        new A() { // a
        });
    A[] a = { // a
    };
    A[] a = { // a
      // b
    };
    A[] a = new A[] { // a
          // b
        };
    A[] a = new A[] {
          /* a */
        };
    A[] a = new A[] {
          /* a */
        };
  }
}
