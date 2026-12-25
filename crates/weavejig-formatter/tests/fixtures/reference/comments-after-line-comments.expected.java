class A {
  void m() {
    foo(
        "a", "b"
        /* c
         */
        // last
        );
    foo(
        "a" // x
        /* c */ );
    foo(
        "a"
        // x
        /* c */ );
    foo(
        "a"
        // x
        /* c
         */ , b);
  }
}
