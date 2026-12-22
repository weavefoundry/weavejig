class IndentTryResources {
  void m() {
    try (A a = b();
        C.D c = e();
        F f =
            g();
        C.D h =
            i();
        F j =
            k +
            l;
        F n =
                o +
                p) {
      x();
    }
    try (
        A a = b();
        C.D c = e()) {
      x();
    }
  }
}
