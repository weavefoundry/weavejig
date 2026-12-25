class A {
  static native boolean a(String string) /*-{
        return !string aaaaaaaaaaaaaaaaaaaaaaaa;
        return !string aaaaaaaaaaaaaaaaaaaaaaaa;
  }-*/;

  static native boolean a(String string) /*-{
return !string aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
  }-*/;

  static native boolean a(String string) /*-{
        return !string aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
  }-*/;

  void f() {
    f(a, /* aaaaaaaaa
      bbbbbbbbbbbbbbbbbbbb */ c);
    f(
        a,
        /* aaaaaaaaa
        bbbbbbbbbbbbbbbbbbbb */
        c);
    f(a, /* aaaaaaaaa
      bbbbbbbbbbbbbbbbbbbb
      bbbbbbbbbbbbbbbbbbbb
      bbbbbbbbbbbbbbbbbbbb
      bbbbbbbbbbbbbbbbbbbb */ c);
    f(a, /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */ c);
    f(a /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */, c);
    f(a, c) /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */;
    f(a, c); /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */
    f(a, c); /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */
    f();
    int x = /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */ f();
    int x = /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */ f();
    int x = /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */ f();
    if (x /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */) {
      f();
    }
    if (x) {
        /* aaaaaaaaa
         * bbbbbbbbbbbbbbbbbbbb */
      f();
    }
  }
}

class B {
  void f() {
    f(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) /* aaaaaaaaa
                                                           * bbbbbbbbbbbbbbbbbbbb */;
    f(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* aaaaaaaaa
                                                          * bbbbbbbbbbbbbbbbbbbb */);
    int x; /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */
  }

  int x; /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */

  int x /* aaaaaaaaa
           * bbbbbbbbbbbbbbbbbbbb */;
}
