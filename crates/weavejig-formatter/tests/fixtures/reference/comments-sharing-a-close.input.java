class A {
  ByteConsumer NOP = t -> {
    /* NOP */ };
  void f() {
    f(a, y -> {
      /* NOP */ });
    f(y -> {
      /* NOP */ });
    y = a(y -> {
      /* NOP */ }).b();
    y = y -> {
      // NOP
      /* NOP */ };
    X x = new B() { 
      /* NOP */ };
  }
}
