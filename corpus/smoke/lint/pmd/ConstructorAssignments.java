package pmd;

/** Probes for the rule AssignmentToNonFinalStatic. */
class ConstructorAssignments1 {
  static int a;
  static final int b;
  int c;
  static int d = 1;
  private static int e;
  static volatile int f;
  static int[] g;
  static Foo h;
  public static int i;

  ConstructorAssignments1() {
    a = 1;
    a++;
    ++a;
    a += 2;
    ConstructorAssignments1.a = 1;
    this.a = 1;
    c = 1;
    d = 2;
    e = 3;
    f = 4;
    g[0] = 1;
    h.x = 2;
    b = 1;
    x.y(a = 3);
    if (a == null) {
      a = 1;
    }
    synchronized (this) {
      a = 1;
    }
    Runnable r =
        () -> {
          a = 1;
        };
    new Object() {
      void m() {
        a = 1;
      }

      {
        a = 2;
      }
    };
    class L {
      L() {
        a = 1;
      }
    }
    (a) = 1;
    int a;
    a = 2;
    Other.q = 1;
  }

  {
    a = 1;
  }

  static {
    a = 1;
  }

  void m() {
    a = 1;
  }

  int z = a = 1;

  class In {
    In() {
      a = 1;
      ConstructorAssignments1.a = 2;
    }

    static int q;
  }

  static class In2 extends ConstructorAssignments1 {
    static int a;

    In2(int e) {
      a = 1;
      ConstructorAssignments1.a = 2;
      e = 2;
      d = 3;
      In.q = 2;
      ConstructorAssignments1.In.q = 3;
      pf = 2;
      super.a = 1;
    }
  }
}

enum ConstructorAssignments2 {
  A;
  static int a;

  ConstructorAssignments2() {
    a = 1;
  }
}
