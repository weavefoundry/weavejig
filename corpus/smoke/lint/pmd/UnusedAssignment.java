package pmd;

import java.util.function.*;

/** Probes for the rule UnusedAssignment. */
class UnusedAssignment1 {
  int f;
  static int sf;
  int g = 1;
  static int sg = 1;
  private int h = 1;
  private final int k;
  int m0;
  private int m1 = 2;
  int m2 = 3;

  UnusedAssignment1(int a) {
    g = a;
    this.h = a;
    k = a;
    sg = 2;
  }

  int a1() {
    int x = 0;
    x = 1;
    return x;
  }

  int a2() {
    int x = 0;
    if (b()) x = 1;
    return x;
  }

  int a3() {
    int x = 0;
    if (b()) x = 1;
    else x = 2;
    return x;
  }

  int a4() {
    int x = 0;
    if (b()) {
      x = 1;
    } else {
      throw new E();
    }
    return x;
  }

  int a5() {
    int x = 0;
    if (b()) {
      return 1;
    }
    x = 3;
    return x;
  }

  int a6() {
    int x = 0;
    return 1;
  }

  int a7() {
    int x;
    x = 0;
    return 1;
  }

  int a8() {
    int x = 0;
    x++;
    return 1;
  }

  int a9() {
    int x = 0;
    x++;
    x++;
    return x;
  }

  int a10() {
    int x = 0;
    x += 1;
    return 1;
  }

  int a11() {
    int x = 0;
    return x++;
  }

  int a12() {
    int x = 0;
    return ++x;
  }

  int a13() {
    int x = 0;
    foo(x++);
    return 1;
  }

  int a14() {
    int x = 0;
    foo(++x);
    return 1;
  }

  int a15() {
    int x = 0;
    foo(x += 2);
    return 1;
  }

  int a16() {
    int x = 0;
    foo(x = 2);
    return 1;
  }

  int a17() {
    int x = 0;
    x = 1;
    x = 2;
    x = 3;
    return x;
  }

  int a18() {
    int x = 5;
    foo(x);
    x = 6;
    return 1;
  }

  int a19(int p) {
    p = 1;
    return p;
  }

  int a20(int p) {
    p = 1;
    return 2;
  }

  int a21(int p) {
    foo(p);
    p = 1;
    return 2;
  }

  int a22() {
    int ignored = 0;
    ignored = 1;
    foo(ignored);
    return 2;
  }

  int a23() {
    int unused = 0;
    unused = 1;
    foo(unused);
    return 2;
  }

  void a24() {
    f = 1;
    f = 2;
  }

  void a25() {
    f = 1;
    foo(f);
    f = 2;
  }

  void a26() {
    f = 1;
    foo();
    f = 2;
  }

  void a27() {
    f = 1;
    this.foo();
    f = 2;
  }

  void a28() {
    f = 1;
    o.foo();
    f = 2;
  }

  void a29() {
    f = 1;
    o.foo(this);
    f = 2;
  }

  void a30() {
    this.f = 1;
    f = 2;
  }

  void a31() {
    sf = 1;
    sf = 2;
  }

  void a32() {
    UnusedAssignment1.sf = 1;
    UnusedAssignment1.sf = 2;
  }

  void a33() {
    o.f = 1;
    o.f = 2;
  }

  void a34() {
    f = 1;
    if (b()) return;
    f = 2;
  }

  void a35() {
    f = 1;
    if (b()) throw new E();
    f = 2;
  }

  void a36() {
    f = 1;
    f++;
    f = 2;
  }

  void a37() {
    f++;
    f = 2;
  }

  void a38() {
    f = 1;
    f += 2;
  }

  void a39() {
    f = 1;
    Runnable r = () -> foo(f);
    f = 2;
  }

  void a40() {
    f = 1;
    new Object() {
      void q() {
        foo(f);
      }
    };
    f = 2;
  }

  void a41() {
    f = 1;
    Runnable r =
        () -> {
          f = 3;
        };
    f = 2;
  }

  void a42() {
    Runnable r =
        () -> {
          f = 3;
          f = 4;
        };
  }

  void a43() {
    Runnable r =
        () -> {
          int x = 3;
          x = 4;
          foo(x);
        };
  }

  void a44() {
    new Object() {
      void q() {
        int x = 3;
        x = 4;
        foo(x);
      }

      int z;

      void w() {
        z = 1;
        z = 2;
        f = 1;
        f = 2;
      }
    };
  }

  void a45() {
    int x = 0;
    class L {
      void q() {
        int y = 3;
        y = 4;
        foo(y);
      }
    }
    x = 1;
    foo(x);
  }

  int a46() {
    int x = 0, y = 1;
    x = y;
    return x;
  }

  int a47() {
    int x = 0;
    int y = x = 3;
    return x + y;
  }

  int a48() {
    int x = 1;
    x = x + 1;
    return x;
  }

  int a49() {
    int x = 1;
    x = x + 1;
    return 2;
  }

  void a50() {
    int x = 1;
    foo(x);
    x = 2;
    foo(x);
    x = 3;
  }

  void a51() {
    final int x;
    x = 1;
  }

  void a52() {
    String s = null;
    s = "a";
    foo(s);
  }

  void a53() {
    boolean s = false;
    s = true;
    foo(s);
    int i = -1;
    i = 3;
    foo(i);
    i = 0;
    i = 3;
    foo(i);
  }

  @SuppressWarnings("unused")
  void a54() {
    int x = 0;
    x = 1;
    foo(x);
  }

  void a55() {
    @SuppressWarnings("unused")
    int x = 0;
    x = 1;
    foo(x);
  }

  void a56() {
    int x = 0;
    x = 1;
  }

  void a57() {
    int x = 0;
    x += 1;
    foo(x);
    x -= 1;
  }

  void a58() {
    long x = o.time();
    x = 1;
    foo(x);
  }

  void a59() {
    for (int i = 0; i < 3; i++) {}
  }

  void a60() {
    int i = 0;
    for (i = 0; i < 3; i++) {}
  }

  void a61() {
    int i;
    for (i = 0; i < 3; i++) {
      break;
    }
  }

  void a62() {
    int[] x = {1};
    x[0] = 2;
    x[0] = 3;
  }

  void a63() {
    int[] x = {1};
    x = new int[2];
    x[0] = 3;
  }
}

class UnusedAssignment4 {
  int a = 1;
  int b = 2;
  int c = a;
  int d = 3;
  int e = 4;
  int g;
  int h = 1;
  int i = 1;
  int j = 1;
  int k = 1;
  int l = 1;
  int m = 1;
  static int sa = 1;
  static int sb = 1;
  volatile int v = 1;
  protected int w = 1;
  @Foo int x1 = 1;
  public int y = 1;
  private int z = 1;
  Runnable r = () -> foo(h);

  static {
    sa = 2;
    foo(sb);
    sb = 2;
  }

  static {
    sc = 2;
  }

  {
    a = 2;
    d = 4;
    e = 5;
    e = 6;
    h = 2;
  }

  UnusedAssignment4() {
    b = 3;
    g = 1;
    i = 2;
    j = 2;
    k = 2;
    foo();
    l = 2;
    o.foo(this);
    m = 2;
    v = 2;
    w = 2;
    x1 = 2;
    y = 2;
    z = 2;
  }

  UnusedAssignment4(int q) {
    b = 4;
    g = 1;
    g = 2;
    j = 2;
    k = 2;
    l = 2;
    m = 2;
    v = 2;
    w = 2;
    x1 = 2;
    y = 2;
    z = 2;
  }

  UnusedAssignment4(long q) {
    this(1);
    b = 4;
    j = 3;
  }

  void foo() {}
}

class UnusedAssignment5 {
  int a = 1;
  int b = 1;
  int c = 1;

  {
    b = 2;
  }

  int d = c;

  {
    c = 2;
  }

  void m() {
    a = 2;
  }
}

class UnusedAssignment7 {
  int a = 1;
  int b = 1;

  UnusedAssignment7() {
    this.a = 1;
  }

  UnusedAssignment7(int x) {
    a = 2;
    b = 2;
  }
}

class UnusedAssignment9 {
  int b = 1;

  UnusedAssignment9(UnusedAssignment9 o) {
    Runnable r =
        () -> {
          b = 2;
        };
  }
}

class UnusedAssignment10 {
  int b = 1;

  UnusedAssignment10(UnusedAssignment10 o) {
    throw new E();
  }

  UnusedAssignment10() {
    b = 2;
  }
}

class UnusedAssignment11 {
  int b = 1;

  UnusedAssignment11(UnusedAssignment10 o) {
    new Object() {
      int q = b;
    };
    b = 2;
  }
}

record UnusedAssignment12(int a, String s) {
  static int q = 1;

  static {
    q = 2;
  }

  UnusedAssignment12 {
    a = 3;
    if (s == null) s = "";
  }
}

record UnusedAssignment13(int a) {
  UnusedAssignment13(int a) {
    a = 3;
    this.a = a;
  }
}

record UnusedAssignment14(int a) {
  UnusedAssignment14 {
    int x = 1;
    x = 2;
    a = 4;
    a = 5;
  }
}

enum UnusedAssignment15 {
  A,
  B;
  int q = 1;
  static int p = 1;

  UnusedAssignment15() {
    q = 2;
    p = 2;
  }

  void m() {
    q = 1;
    q = 2;
  }
}

enum UnusedAssignment16 {
  A {
    void m() {
      int x = 0;
      x = 1;
      foo(x);
      q = 1;
      q = 2;
    }

    int s = 1;

    {
      s = 2;
    }
  };
  int q;
}

interface UnusedAssignment17 {
  int q = 1;

  default void m() {
    int x = 0;
    x = 1;
    foo(x);
  }

  static void n() {
    int x = 0;
    x = 1;
    foo(x);
  }
}

class UnusedAssignment18 {
  int a = 1;
  int b = 1;
  int c = 1;
  int e = 1;

  UnusedAssignment18() {
    a = 2;
    init();
  }

  UnusedAssignment18(int q) {
    this.init();
    a = 2;
    b = 2;
    new Foo();
    c = 2;
    new UnusedAssignment18();
    e = 2;
  }
}

class UnusedAssignment19 {
  int a = 1, b = 2;

  UnusedAssignment19() {
    b = 3;
  }
}

class UnusedAssignment20 {
  int a = 1;

  UnusedAssignment20() {
    try {
      a = foo.x();
    } catch (E e) {
      a = 2;
    }
  }
}

class UnusedAssignment21 {
  int a = 1;

  UnusedAssignment21() {
    try {
      a = foo.x();
    } catch (E e) {
    }
  }
}

class UnusedAssignment22 {
  @SuppressWarnings("unused")
  int a = 1;

  int b = 1;

  @SuppressWarnings("unused")
  UnusedAssignment22() {
    a = 3;
    b = 2;
    int x = 1;
    x = 2;
    foo.x(x);
  }
}

@SuppressWarnings("all")
class UnusedAssignment23 {
  int b = 1;

  UnusedAssignment23() {
    b = 2;
    int x = 1;
    x = 2;
    foo.x(x);
  }
}

class UnusedAssignment24<T> {
  int b = 1;

  UnusedAssignment24() {
    while (foo.q()) {
      b = 2;
    }
    b = 3;
  }

  class In {
    int b = 1;

    In() {
      b = 2;
      UnusedAssignment24.this.b = 3;
      UnusedAssignment24.this.b = 4;
    }
  }
}

class UnusedAssignment25 {
  int b = 1;
  Object o =
      new Object() {
        int c = 1;

        {
          c = 2;
          b = 2;
        }
      };

  {
    b = 3;
  }
}

class UnusedAssignment26 {
  int b = 1;
  Object o =
      new Object() {
        int c = 1;

        {
          c = 2;
          c = 3;
          int z = 1;
          z = 2;
        }
      };

  {
    b = 3;
  }
}

class UnusedAssignment27 {
  int b = foo.a();
  int c = 1;
  int d = foo.a(b);

  UnusedAssignment27() {
    b = 3;
    c = 3;
  }
}

class UnusedAssignment28 {
  boolean used = false;

  UnusedAssignment28(boolean u) {
    this.used = u;
  }

  int x = 0;

  UnusedAssignment28(int u) {
    used = u > 0;
    x += u;
  }
}

class UnusedAssignment6 {
  volatile int v = 1;
  volatile int w = 1;
  private volatile int z = 1;

  UnusedAssignment6() {
    v = 2;
  }

  void a2() {
    int x = 0;
    for (int i = 0; i < 3; i++) {
      x++;
    }
  }

  void a3() {
    int x = 0;
    for (int i = 0; i < 3; i++) {
      x += i;
    }
  }

  void a4() {
    int x = 0;
    for (int i = 0; i < 3; i++) {
      x = x + i;
    }
  }

  void a5() {
    int x = 0;
    for (int i = 0; i < 3; i++, x++) {
      foo();
    }
  }

  void a6() {
    int x = 0;
    for (int i = 0; i < 3; i++, ++x) {
      foo();
    }
  }

  void a8() {
    int x = 0;
    while (++x < 3) {
      foo();
    }
  }

  void a9() {
    int x = 0;
    while (b()) {
      foo(x++);
    }
  }

  void b1() {
    int x = 0;
    while (b()) {
      foo(x += 1);
    }
  }

  void b2() {
    int x = 0;
    x++;
    x++;
  }

  void b3() {
    int x = 0;
    while (b()) {
      x++;
      x--;
    }
  }

  void b4() {
    int x = 0;
    while (b()) {
      if (c()) x++;
      else x--;
    }
  }

  void b5() {
    while (b()) {
      int x = 0;
      x++;
    }
  }

  int b6() {
    int x = 0;
    while (b()) {
      x++;
      if (c()) return x;
    }
    return 1;
  }

  void b7() {
    String s = "";
    for (String t : ts) {
      s += t;
      s = s + t;
      s = t + s;
    }
  }

  void b8() {
    int x = 0;
    while (b()) {
      x = foo(x);
    }
  }

  void b9() {
    int x = 0;
    while (b()) {
      x--;
    }
    x = 1;
    foo(x);
  }

  int c1() {
    int x = 0;
    while (true) {
      int y = x++;
    }
  }

  int f;

  void c2() {
    while (b()) {
      f++;
      foo.x(f);
      f = 0;
    }
  }

  int c3() {
    int x = 1;
    try {
      foo();
      x = 2;
      foo();
      x = 3;
    } finally {
      foo();
    }
    return x;
  }

  int c4() {
    int x = 1;
    try {
      if (b()) return 1;
      x = 2;
    } finally {
      foo();
    }
    return x;
  }

  int c5() {
    int x = 1;
    try {
      x = foo();
    } finally {
      foo(x);
    }
    return x;
  }

  int c6() {
    int x = 1;
    while (b()) {
      try {
        if (b()) break;
        if (c()) continue;
        x = foo();
      } finally {
        foo();
      }
      x = 4;
    }
    return x;
  }

  int c7() {
    int x = 1;
    int y = 2;
    try {
      x = foo();
    } finally {
      y = foo();
      y = 3;
      try {
        foo();
        y = 4;
      } finally {
        foo();
      }
    }
    return x + y;
  }
}

class UnusedAssignment7 {
  int a = 1;
  int b = 2;

  UnusedAssignment7() {
    this(1);
  }

  UnusedAssignment7(int x) {
    a = x;
    b = x;
  }
}

class UnusedAssignment8 {
  int a = 1;

  UnusedAssignment8() {
    this(1);
    foo(a);
  }

  UnusedAssignment8(int x) {
    a = x;
  }
}
