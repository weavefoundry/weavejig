class A { 
  /** Foo **/
  int a;
  /** Foo* **/
  int a;
  /** Foo * */
  int a;
  /** Foo *b* **/
  int a;
  /** **/
  int a;
  /*** Foo */
  int a;
  /**
   * Foo **/
  int a;
  /**
   * Foo
   ***/
  int a;
  /**
   * Foo
   * **/
  int a;
  /**
   ** Foo
   ** bar
   */
  int a;
  void m() {
    a(() -> {

      // c
      a();
    });
    {

      // c
      a();
    }
    synchronized (b) {

      // c
      a();
    }
    switch (a) {

      // c
      case 1: {

        // c
        a();
      }
      case 2: 

        // c
        a();
      case 3: // d

        a();
    }
    switch (a) {

      // c
      case 1 -> {

        // c
        a();
      }
    }
    a(() -> {

      // c
    });
    a(() -> { // d

      // c
      a();
    });
    a(() -> { // d

      a();
    });
    if (a) { // d

      a();
    }
    new A() {

      // c
      int b;
    };
    int[] a = {

      // c
      1, 2 };
    int[] a = {

      1,

      2 };
  }
}
class A {

  int a;
}
class A { // c

  int a;
}
class A { 

  // c

  int a;
}
enum A {

  A, 

  B

  , C;

  int a;
}
