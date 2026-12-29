package pmd;

/** Probes for the rule SingularField. */
class SingularField1 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField2 {
  private int f;

  void a() {
    f = 1;
  }
}

class SingularField3 {
  private int f;

  void a() {
    o.x(f);
  }
}

class SingularField4 {
  private int f = 1;

  void a() {
    f = 2;
    o.x(f);
  }
}

class SingularField5 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  void b() {
    f = 1;
    o.x(f);
  }
}

class SingularField6 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  void b() {
    o.x(f);
  }
}

class SingularField7 {
  private int f;

  void a() {
    f = 1;
  }

  void b() {
    f = 1;
    o.x(f);
  }
}

class SingularField8 {
  private int f;

  void a() {
    f = 1;
    foo();
  }

  void foo() {}
}

class SingularField9 {
  private int f;

  void a() {
    f = 1;
    foo();
    o.x(f);
  }

  void foo() {}
}

class SingularField10 {
  private int f;

  SingularField10() {
    f = 1;
    o.x(f);
  }
}

class SingularField11 {
  private int f;

  SingularField11() {
    f = 1;
  }
}

class SingularField12 {
  private int f;

  SingularField12() {
    f = 1;
  }

  void a() {
    f = 2;
    o.x(f);
  }
}

class SingularField13 {
  private final int f;

  SingularField13() {
    f = 1;
    o.x(f);
  }
}

class SingularField14 {
  private final int f = 1;

  void a() {
    o.x(f);
  }
}

class SingularField15 {
  private static int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField16 {
  private static int f;

  static void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField17 {
  private static int f;

  static {
    f = 1;
    o.x(f);
  }
}

class SingularField18 {
  private int f;

  {
    f = 1;
    o.x(f);
  }
}

class SingularField19 {
  private int f;

  void a() {
    f = 1;
    Runnable r = () -> o.x(f);
  }
}

class SingularField20 {
  private int f;

  void a() {
    Runnable r =
        () -> {
          f = 1;
          o.x(f);
        };
  }
}

class SingularField21 {
  private int f;

  void a() {
    f = 1;
    new Object() {
      int q = f;
    };
  }
}

class SingularField22 {
  private int f;

  void a() {
    new Object() {
      void b() {
        f = 1;
        o.x(f);
      }
    };
  }
}

class SingularField23 {
  private int f;

  class D {
    void b() {
      f = 1;
      o.x(f);
    }
  }
}

class SingularField24 {
  private int f;

  class D {
    void b() {
      SingularField24.this.f = 1;
      o.x(SingularField24.this.f);
    }
  }
}

class SingularField25 {
  private int f;

  void a() {
    this.f = 1;
    o.x(this.f);
  }
}

class SingularField26 {
  private int f;

  void a(SingularField26 c) {
    c.f = 1;
    o.x(c.f);
  }
}

class SingularField27 {
  private int f;

  void a(SingularField27 c) {
    f = 1;
    o.x(f);
    c.f = 2;
  }
}

class SingularField28 {
  private int f;

  void a(SingularField28 c) {
    f = 1;
    o.x(f, c.f);
  }
}

class SingularField29 {
  private int f;

  void a() {
    if (b) {
      f = 1;
    }
    o.x(f);
  }
}

class SingularField30 {
  private int f;

  void a() {
    if (b) {
      f = 1;
      o.x(f);
    }
  }
}

class SingularField31 {
  private int f;

  void a() {
    if (b) {
      f = 1;
    } else {
      f = 2;
    }
    o.x(f);
  }
}

class SingularField32 {
  private int f;

  void a() {
    f++;
  }
}

class SingularField33 {
  private int f;

  void a() {
    f = 1;
    f++;
    o.x(f);
  }
}

class SingularField34 {
  private int f;

  void a() {
    f += 1;
    o.x(f);
  }
}

class SingularField35 {
  private int[] f;

  void a() {
    f = new int[1];
    f[0] = 2;
  }
}

class SingularField36 {
  private int[] f;

  void a() {
    f[0] = 2;
  }
}

class SingularField37 {
  int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField38 {
  protected int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField39 {
  @Foo private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField40 {
  @Deprecated private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField41 {
  @lombok.Setter private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField42 {
  @SuppressWarnings("unused")
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField43 {
  private volatile int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField44 {
  private transient int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField45 {
  private int f, g;

  void a() {
    f = 1;
    g = 2;
    o.x(f, g);
  }
}

class SingularField46 {
  private Object f = new Object();

  void a() {
    synchronized (f) {
    }
    f = null;
  }
}

class SingularField47 {
  private Object f;

  void a() {
    f = 1;
    synchronized (this) {
      o.x(f);
    }
  }
}

class SingularField48 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
    f = 2;
  }
}

class SingularField49 {
  private int f;

  int a() {
    f = 1;
    return f;
  }
}

class SingularField50 {
  private int f;

  int a() {
    return f = 1;
  }
}

class SingularField51 {
  private int f;

  int a() {
    if (b) return 1;
    f = 1;
    return f;
  }
}

class SingularField52 {
  private int f;

  int a() {
    f = 1;
    return this.f + foo(this);
  }
}

class SingularField53 {
  private int f;

  int a() {
    f = 1;
    return o.x(this);
  }
}

class SingularField54 {
  private int f;

  void a() {
    try {
      f = o.x();
    } catch (E e) {
    }
    o.x(f);
  }
}

class SingularField55 {
  private int f;

  void a() {
    try {
      f = o.x();
      o.x(f);
    } catch (E e) {
    }
  }
}

class SingularField56 {
  private int f;

  void a() {
    try {
      f = o.x();
    } finally {
      o.x(f);
    }
  }
}

class SingularField57 {
  private int f;

  void a() {
    while (b) {
      f = 1;
      o.x(f);
    }
  }
}

class SingularField58 {
  private int f;

  void a() {
    while (b) {
      f = 1;
    }
    o.x(f);
  }
}

class SingularField59 {
  private int f;

  void a() {
    for (f = 0; f < 3; f++) {}
  }
}

class SingularField60 {
  private int f;
  int g = f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField61 {
  private int f;
  int g = 1;

  void a() {
    int f = 1;
    o.x(f);
  }
}

class SingularField62 {
  private int f = o.x();

  SingularField62() {
    o.x(f);
  }
}

class SingularField63 {
  private int f = o.x();

  SingularField63() {
    f = 2;
    o.x(f);
  }
}

class SingularField64 {
  private int f = o.x();

  {
    o.x(f);
  }
}

class SingularField65 {
  private int f = o.x();
  int g = f;
}

class SingularField66 {
  private int f;
  int g = (f = 1);
}

class SingularField67 {
  private int f;
  int g = (f = 1) + f;
}

class SingularField68 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  @Test
  void b() {
    f = 1;
  }
}

class SingularField69 {
  private int f;

  void a() {
    f = 1;
    super.x();
  }
}

class SingularField70 {
  private int f;

  void a() {
    f = 1;
    super.x();
    o.x(f);
  }
}

class SingularField71 {
  private int f;

  void a() {
    f = 1;
    b();
    o.x(f);
  }

  void b() {
    o.x(f);
  }
}

class SingularField72 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
    class L {
      void m() {
        o.x(f);
      }
    }
  }
}

class SingularField73 {
  private int f;

  void a() {
    class L {
      int f;

      void m() {
        f = 1;
        o.x(f);
      }
    }
  }
}

class SingularField74 {
  private int f;

  void a() {
    switch (b) {
      case 1:
        f = 1;
        break;
      default:
        f = 2;
    }
    o.x(f);
  }
}

class SingularField75 {
  private int f;

  void a() {
    f = 1;
    x(f);
    f = o.x();
    x(f);
  }
}

class SingularField76 {
  private int f = 3;

  void a() {}
}

class SingularField77 {
  private int f;
}

class SingularField78 {
  private int f;

  void a() {
    f = f;
  }
}

class SingularField79 {
  private int f;

  void a() {
    f = f + 1;
    o.x(f);
  }
}

class SingularField80 {
  private int f;

  void a() {
    do {
      f = 1;
    } while (f > 2);
  }
}

class SingularField81 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  int getF() {
    return f;
  }
}

class SingularField82 {
  private int f;

  void a() {
    int g = f = 1;
  }
}

class SingularField83 {
  private int f;

  void a() {
    o.x(f = 1);
  }
}

class SingularField87 {
  private int f;

  void a() {
    assert f > 1;
    f = 2;
  }
}

class SingularField88 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  static class D {
    void m(SingularField88 c) {
      o.x(c.f);
    }
  }
}

class SingularField89 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }

  static class D {
    void m(SingularField89 c) {
      c.f = 2;
    }
  }
}

class SingularField90 {
  private static int f;

  void a() {
    SingularField90.f = 1;
    o.x(SingularField90.f);
  }
}

class SingularField91 {
  private static int f;

  void a() {
    f = 1;
    foo();
    o.x(f);
  }
}

class SingularField92 {
  private int f;

  void a() {
    f = 1;
    if (b) return;
    o.x(f);
  }
}

class SingularField93 {
  private int f;

  void a() {
    throw f = o.x();
  }
}

class SingularField94 {
  private Foo f;

  void a() {
    f.x = 1;
  }
}

class SingularField95 {
  private Foo f;

  void a() {
    f = new Foo();
    f.x = 1;
  }
}

class SingularField96 {
  private Foo f;

  void a() {
    f = new Foo(this);
  }
}

class SingularField97 {
  private Foo f;

  void a() {
    f = new Foo() {};
    f.run();
  }
}

class SingularField98 {
  private Foo f;

  void a() {
    f =
        new Foo() {
          void m() {
            b();
          }
        };
    f.run();
  }
}

interface SingularField200 {
  private void a() {}
}

enum SingularField201 {
  A;
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

record SingularField202(int q) {
  private static int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField203 {
  Object o =
      new Object() {
        private int f;

        void a() {
          f = 1;
          o.x(f);
        }
      };
}

@lombok.Data
class SingularField204 {
  private int f;

  void a() {
    f = 1;
    o.x(f);
  }
}

class SingularField205<T> {
  private T f;

  <Q> void a(Q q) {
    f = q;
    o.x(f);
  }
}
