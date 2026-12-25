class A {
    static native boolean a(String string) /*-{
        return !string;
  }-*/;
    static native boolean b(String string) /*{
        return !string;
  }*/;
    static native boolean c(String string) /*-{
return !string;
   }-*/;
    /*-{
        return !string;
      }-*/;
    /*-{
        return !string;
      }-*/
    int x;
    int y = /*-{
        return !string;
      }-*/ 1;
    static native boolean e(String string) /*-
        return !string;
      -*/;
    static native boolean f(String string) /*-{ }-*/;
    static native boolean g(String string) /* {
      a
      }*/;
    static native boolean h(String string) /* a
      * a
      * b */;
}
