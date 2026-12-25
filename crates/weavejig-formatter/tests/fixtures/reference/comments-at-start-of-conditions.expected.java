class A {
  void f() {
    if (/* a */ b) {}
    if (/* a */ b != null) {}
    if (/* a */ b.c() != null) {}
    if (/* a */ b.c()) {}
    if (/* a */ c()) {}
    if (/* a */ !c) {}
    if (/* a */ (c)) {}
    if (/* a */ b && c) {}
    if (/* a */ b instanceof C) {}
    if (/* a */ b ? c : d) {}
    if (/* a */ b = c) {}
    if (/* a */ b.c) {}
    if (/* a */ b[1]) {}
    if (/* a */ (C) b) {}
    if (/* a */ new C()) {}
    if (/* a */ c(d, e)) {}
    if (b && /* a */ c && d) {}
    if (/* a */ b) {}
    if (/* a */ b != null) {}
    while (
    /* a */ b && c) {}
    while (
    /* a */ b) {}
    switch (
    /* a */ b + c) {
    }
    synchronized (/* a */ b + c) {
    }
    do {} while (
    /* a */ b + c);
    x = (/* a */ b + c);
    x = (/* a */ b);
    f(/* a */ b + c);
    f(/* a */ b + c, d);
    f(e, /* a */ b + c);
    return /* a */ b + c;
  }
}
