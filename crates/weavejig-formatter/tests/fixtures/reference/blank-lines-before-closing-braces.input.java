class A {
  void f() {
    a();
    /** x */

  }
  void f() {
    a();
    /* x */

  }
  void f() {
    a();
    // x

  }
  void f() {
    a();
    /**
     * x
     */

  }
  void f() {
    /** x */

  }
  void f() {
    /** x */


    a();
  }
  void f() {
    /* x */


    a();
  }
  void f() {
    a();
    /// x

  }
  void f() {
    a();
    /*** x */

  }
  void f() {
    a();
    /**/

  }
  int a;
  /** x */

}
class A {
  int a;
  /* x */

}
class A {
  int a;
  /// x

}
class A {
  int a;
  /*** x */

}
class A {
  void f() {
    switch (a) {

      case 1:

      case 2:
        b();

      case 3:

        c();
      // x

      case 4:

      // y
      case 5:

      default:

        a();

    }
    switch (a) {

      case 1 -> b();

      case 2 ->

        b();


      default -> { a(); }

    }
    int[] a = {
      1,
      /** x */

    };
    int[] a = {
      1
      /** x */

    };
    int[] a = {
      1
      /* x */

    };
    int[] a = {
      1
      // x

    };
  }
}
