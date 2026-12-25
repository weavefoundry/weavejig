class A { //$NON-NLS-1$
  int x; // $NON-NLS-2$
  int x = 1; // $NON-NLS-3$
  int x =
      aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
          .bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb(ccccccccccccccccc); // $NON-NLS-4$

  int f(
      int a, // $NON-NLS-5$
      int b) { // $NON-NLS-6$
    f(); //$NON-NLS-7$
    f(a, b); // $NON-NLS-8$
    f(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb); //$NON-NLS-9$
    x =
        f(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb); //$NON-NLS-10$
    x = 1; // $NON-NLS-11$
    return x; //$NON-NLS-12$
    return f(x, "a"); // $NON-NLS-13$
    return f(
        x, //$NON-NLS-14$
        "a"); //$NON-NLS-15$
    if (x) { //$NON-NLS-16$
      f(); //$NON-NLS-17$
    } //$NON-NLS-18$
    if (x.y("a")) { // $NON-NLS-19$
    }
    if (x.y("a") && x.y("b")) { // $NON-NLS-20$
    }
    if (x.y("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        && x.y("bbbbbbbbbbbbbbbbbbbbbbbbbbbbb")) { // $NON-NLS-21$
    }
    if (x.y("a") // $NON-NLS-22$
        && x.y("b")) { // $NON-NLS-23$
    }
    x.y("a").z("b").c("d"); // $NON-NLS-24$
    x.y("a")
        .z("b")
        .c("d")
        .eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee(
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"); //$NON-NLS-25$
    x.y("a") // $NON-NLS-26$
        .z("a") // $NON-NLS-27$
        .z("a"); // $NON-NLS-28$
    throw new X("a"); // $NON-NLS-29$
    int x = f("a"); // $NON-NLS-30$
    int x; // $NON-NLS-31$
    x =
        "a" //$NON-NLS-32$
            + "b"; //$NON-NLS-33$
    switch (x) {
      case "a": //$NON-NLS-34$
        break; //$NON-NLS-35$
    }
    String[] a = {
      "b", //$NON-NLS-36$
      "c" //$NON-NLS-37$
    };
  } //$NON-NLS-38$

  @A("b") // $NON-NLS-39$
  int y;

  enum X {
    A("a"), // $NON-NLS-40$
    B("a"); // $NON-NLS-41$
  }
}
