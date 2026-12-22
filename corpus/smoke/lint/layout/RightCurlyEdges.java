package layout;

class RightCurlyEdges {
  void m1() {};
  void m2() { return; };
  static {};
  {};
  enum N1 {};
  enum N2 { A };
  interface N3 {};
  record N4() {};
  @interface N5 {};
  RightCurlyEdges() {};
  class N6 { int a; }; class N7 {}
  void semis(int x, Object o) throws Exception {
    if (x > 0) {};
    if (x > 0) { x++; };
    for (;;) {};
    do {} while (x > 0);;
    try {} finally {};
    try { x++; } finally { x--; };
    switch (x) {};
    switch (x) { default: break; };
    if (x > 0) {} else {};
    class Local {}; class Local2 { int a; };
  }
  void switches(int x) {
    switch (x) {} x++;
    switch (x) {
    } x++;
    switch (x) { default -> {} }
    switch (x) { default -> { } }
    switch (x) { default -> x++; }
    int y = switch (x) { default -> 1; } + 1;
    y = foo(switch (x) { default -> 1; });
    y = foo(switch (x) {
      default -> 1;
    });
    y = foo(switch (x) {
      default -> 1;
    }
    );
    y = switch (x) {
      default -> 1;
    }
    ;
    y = (switch (x) {
      default -> 1;
    });
    y = switch (x) {
      default -> { yield 1; }
    };
    y = switch (x) {
      default: yield 1;
    };
    y = switch (x) {
      default: { yield 1; }
    };
    y = switch (x) {
      case 1: {
        yield 1; }
      default: {
        yield 1;
      } };
    switch (x) {
      case 1: x++; {
        x++; } break;
      case 2: {
        x++;
      }
      {
        x++; }
      case 3: x++; { x--; } x++;
      default:
    }
  }
  int foo(int a) { return a; }
  void tries(int x) throws Exception {
    try (AutoCloseable c = null) {}
    try (AutoCloseable c = null) { }
    try (AutoCloseable c = null) {
    }
    try (AutoCloseable c = null) {} x++;
    try (AutoCloseable c = null) {} finally {}
    try {} catch (Exception e) {}
    try {
    } catch (Exception e) {}
    try {
    } catch (Exception e) {
    } x++;
    try {
      x++;
    } catch (Exception e) {
      x--;
    } finally {
      x = 0;
    } x++;
    do {}
    while (x > 0);
    do { }
    while (x > 0);
    do {} while (x > 0); x++;
    do {
      x++; }
    while (x > 0);
    if (x > 0) {}
    if (x > 0) {} x++;
    if (x > 0) x++; else {}
    if (x > 0) x++; else { x--; }
    if (x > 0) x++; else {
      x--; }
    if (x > 0) {} else x++;
    if (x > 0) { x--; } else x++;
    if (x > 0) {
      x--;
    } else x++;
    if (x > 0) {
      x--;
    }
    else x++;
    if (x > 0) {
      x--;
    } else
      x++;
  }
  enum G1 { A, B, }
  enum G2 { A { }, B {} }
  enum G3 { A { void m() {} }, B }
  enum G4 { A(1), B(2); G4(int x) {} }
  enum G5 {
    A, B; }
  enum G6 {
    A,
    B }
  enum G7 { A,
    B
  }
  enum G8 { A; int x; }
  enum G9 { ; }
  enum G10 { A } enum G11 { B }
  enum G12 {
    A
  } enum G13 { B }
  enum G14 { A };
  Runnable lam = () -> { if (true) { } };
  Runnable lam2 = () -> { if (true) {} };
  Runnable lam3 = () -> {
    if (true) {
    } };
  Runnable lam4 = () -> {
    if (true) {
    }};
  Object arr = new Object[] { new Object() { void m() {
  } } };
}
