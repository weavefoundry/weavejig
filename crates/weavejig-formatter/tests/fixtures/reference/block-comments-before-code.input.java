class A {
  void m() {
    f(
      /* itemReporter */ item, b);
    f(
      /* itemReporter */
      item, b);
    f(a,
      /* itemReporter */ item, b);
    f(a,
      /* itemReporter */
      item, b);
    f(a,
      /* itemReporter= */ item, b);
    f(a,
      /* itemReporter= */
      item, b);
    f(
      /* item reporter */ item, b);
    f(
      /* item reporter */
      item, b);
    f(
      /* item.reporter */ item, b);
    f(
      /** itemReporter */ item, b);
    f(
      /* itemReporter */ /* b */ item, b);
    f(
      /*itemReporter*/ item, b);
    f(
      /* itemReporter = */ item, b);
    f(
      /* itemReporter... */ item, b);
    f(
      /* */ item, b);
    f(
      /* itemReporter */ a.b(), b);
    f(
      /* itemReporter */ -1, b);
    f(
      /* itemReporter */ () -> 1, b);
    f(
      /* item reporter */ x -> 1);
    f(
      /* item reporter */ x);
    a =
      /* item */ b;
    a =
      /* item= */ b;
    int a =
      /* item */ b;
    return
      /* item */ b;
    a = b +
      /* item */ b;
    x = new int[] {
      /* item */ b, c};
    (
      /* item */ b).c();
  }
  void m(
    /* item */ int b) {}
  void m(int a,
    /* item */ int b) {}
}
