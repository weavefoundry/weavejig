package layout;

import java.util.function.*;

class RightCurlies {
  enum E1 { A, B }
  enum E2 { A, B; }
  enum E3 { A, B; void m() {} }
  enum E4 { A, B
  }
  enum E5 {
    A, B }
  enum E6 { }
  enum E7 {}
  class C1 {};
  class C2 {
  };
  class C3 { int a; };
  interface I1 { void m(); } interface I2 {}
  void empties(int x, Object o) throws Exception {
    if (x > 0) { /* c */ }
    if (x > 0) { // c
    }
    if (x > 0) {
      // c
    }
    while (x > 0) {} x++;
    while (x > 0) { } x++;
    for (;;) {}
    for (;;) { }
    for (;;) {
    }
    for (;;)
    {
    }
    if (x > 0) {} else if (x < 0) {} else {}
    if (x > 0) {
    } else if (x < 0) {
    } else {
    }
    if (x > 0) { } else { }
    if (x > 0) {}
    else {}
    try {} catch (Exception e) {} finally {}
    try { } catch (Exception e) { } finally { }
    try {
    } catch (Exception e) {
    } finally {
    }
    do {} while (x > 0);
    do { } while (x > 0);
    do {
    } while (x > 0);
    do {
    }
    while (x > 0);
    synchronized (o) {}
    switch (x) {}
    switch (x) { }
    switch (x) {
    }
    switch (x) { default: }
    switch (x) { case 1: {} default: { } }
    switch (x) {
      case 1: {
      }
      case 2: {
      } break;
      case 3: {
        x++;
      } break;
      case 4: {
        x++;
      } case 5: {
        x++;
      }
      default: {
        x++; } }
    switch (x) {
      case 1 -> {}
      case 2 -> { }
      case 3 -> {
      }
      case 4 -> { x++; }
      case 5 -> {
        x++; }
      default -> {
        x++;
      } }
  }
  void singles(int x, Object o) throws Exception {
    if (x > 0) { x++; } else {
      x--;
    }
    if (x > 0) {
      x++;
    } else { x--; }
    if (x > 0) { x++; } else if (x < 0) { x--; } else { x = 0; }
    if (x > 0) { x++; } else if (x < 0) { x--; }
    else { x = 0; }
    try { x++; } finally {
      x--;
    }
    try {
      x++;
    } catch (Exception e) { x--; }
    do { x++; } while (x < 0); x++;
    do { x++; }
    while (x < 0);
    while (x > 0) { x--; } // c
    while (x > 0) { x--; } /* c */
    while (x > 0) {
      x--;
    } // c
    while (x > 0) {
      x--;
    } /* c */ x++;
    for (;;) { break; } x++;
    if (x > 0) { x++; } x++;
    if (x > 0) { x++; } else { x--; } x++;
    if (x > 0) {
      x++;
    } else { x--; } x++;
    if (x > 0) { x++;
    }
    if (x > 0) { x++;
    } else { x--;
    }
    int y = switch (x) { default -> 1; };
    y = switch (x) {
      default -> 1;
    };
    y = switch (x) {
      default -> 1; };
    y = foo(switch (x) {
      default -> 1;
    }, 2);
    y = switch (x) {
      default -> 1;
    } + 2;
    synchronized (o) { x++; } synchronized (o) { x++; }
    try (AutoCloseable c = null) { x++; }
    try (AutoCloseable c = null) {
      x++; }
  }
  int foo(int a, int b) { return a; }
  static { } static {}
  static {
  } static { int a; }
  { } {}
  {
  } { int b; }
  RightCurlies() {} RightCurlies(int a) { } RightCurlies(int a, int b) { this(); }
  record R1(int a) { R1 {} }
  record R2(int a) { R2 { } }
  record R3(int a) { R3 { int b = a; } }
  record R4(int a) {}
  record R5(int a) { }
  @interface A1 {} @interface A2 { }
  @interface A3 { int v(); }
  void m1() {} void m2() {}
  void m3() {
  } void m4() {}
  void m5() { return; } void m6() { return; }
  void m7() {
    return; } void m8() {
  }
  void m9() {
    // c
  }
  void m10() { /* c */ }
  void m11() { // c
  }
  void m12() {
    return;
  } // c
  void m13() {
    return;
  } /* c */ void m14() {}
  void m15() {} // c
  void m16() {} /* c */
  void m17() { } // c
  Runnable r = new Runnable() { public void run() { } };
  Runnable r2 = new Runnable() {
    public void run() {
    } };
  Runnable r3 = new Runnable() {
    public void run() {
    }};
}
