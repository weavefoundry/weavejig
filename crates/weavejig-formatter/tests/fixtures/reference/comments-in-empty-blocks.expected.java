class A {
  void f() {
    if (a) {/* a */ }
    while (a) {
      /* a */ }
    for (; ; ) {
      /* a */ }
    for (int x : y) {
      /* a */ }
    if (a) {
      b();
    } else {
      /* a */ }
    if (a) {
      /* a */ } else {
      b();
    }
    do {
      /* a */ } while (a);
    try {
      /* a */ } finally {
      /* b */ }
    try {
      a();
    } catch (A e) {
      /* b */ }
    {
      /* a */ }
    synchronized (a) {
      /* a */ }
    x = () -> {/* a */ };
    x = new A() {/* a */ };
    if (a) {
      b();
      /* a */ }
    while (a) {
      b();
      /* a */ }
  }

  static {
    /* a */ }
}
