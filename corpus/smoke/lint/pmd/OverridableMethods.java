package pmd;

/** Probes for the rule ConstructorCallsOverridableMethod. */
class OverridableMethods1 {
  OverridableMethods1() {
    a();
  }

  void a() {}
}

class OverridableMethods2 {
  OverridableMethods2() {
    a();
  }

  public void a() {}
}

class OverridableMethods3 {
  OverridableMethods3() {
    a();
  }

  protected void a() {}
}

class OverridableMethods4 {
  OverridableMethods4() {
    a();
  }

  private void a() {}
}

class OverridableMethods5 {
  OverridableMethods5() {
    a();
  }

  final void a() {}
}

class OverridableMethods6 {
  OverridableMethods6() {
    a();
  }

  static void a() {}
}

class OverridableMethods7 {
  OverridableMethods7() {
    this.a();
  }

  void a() {}
}

class OverridableMethods8 {
  OverridableMethods8() {
    super.a();
  }

  void a() {}
}

class OverridableMethods9 {
  OverridableMethods9(OverridableMethods9 c) {
    c.a();
  }

  void a() {}
}

class OverridableMethods10 {
  OverridableMethods10() {
    b();
  }

  private void b() {
    a();
  }

  void a() {}
}

class OverridableMethods11 {
  OverridableMethods11() {
    b();
  }

  final void b() {
    a();
  }

  void a() {}
}

class OverridableMethods12 {
  OverridableMethods12() {
    b();
  }

  void b() {
    a();
  }

  void a() {}
}

class OverridableMethods13 {
  OverridableMethods13() {
    b();
  }

  static void b() {
    a();
  }

  static void a() {}
}

class OverridableMethods14 {
  OverridableMethods14() {
    b();
  }

  private void b() {
    c();
  }

  private void c() {
    a();
  }

  void a() {}
}

class OverridableMethods15 {
  OverridableMethods15() {
    b();
  }

  private void b() {
    this.a();
  }

  void a() {}
}

class OverridableMethods16 {
  OverridableMethods16() {
    b(this);
  }

  private void b(OverridableMethods16 c) {
    c.a();
  }

  void a() {}
}

class OverridableMethods17 {
  OverridableMethods17() {
    Runnable r = () -> a();
  }

  void a() {}
}

class OverridableMethods18 {
  OverridableMethods18() {
    Runnable r =
        () -> {
          a();
        };
  }

  void a() {}
}

class OverridableMethods19 {
  OverridableMethods19() {
    Runnable r = this::a;
  }

  void a() {}
}

class OverridableMethods20 {
  OverridableMethods20() {
    new Object() {
      void q() {
        a();
      }
    };
  }

  void a() {}
}

class OverridableMethods21 {
  OverridableMethods21() {
    new Object() {
      {
        a();
      }
    };
  }

  void a() {}
}

class OverridableMethods22 {
  {
    a();
  }

  void a() {}
}

class OverridableMethods23 {
  static {
    a();
  }

  static void a() {}
}

class OverridableMethods24 {
  int f = a();

  int a() {
    return 1;
  }
}

class OverridableMethods25 {
  Runnable f = () -> a();

  void a() {}
}

class OverridableMethods26 {
  Runnable f = this::a;

  void a() {}
}

class OverridableMethods27 {
  OverridableMethods27() {
    b(a());
  }

  private void b(int i) {}

  int a() {
    return 1;
  }
}

class OverridableMethods28 {
  OverridableMethods28() {
    a(1);
  }

  void a(int i) {}

  private void a(String s) {}
}

class OverridableMethods29 {
  OverridableMethods29() {
    a("x");
  }

  void a(int i) {}

  private void a(String s) {}
}

class OverridableMethods30 {
  OverridableMethods30() {
    a(q);
  }

  void a(int i) {}

  private void a(String s) {}
}

class OverridableMethods31 {
  OverridableMethods31() {
    this(a());
  }

  OverridableMethods31(int i) {}

  int a() {
    return 1;
  }
}

class OverridableMethods32 {
  OverridableMethods32() {
    this(1);
    a();
  }

  OverridableMethods32(int i) {
    a();
  }

  void a() {}
}

class OverridableMethods33 {
  OverridableMethods33() {
    super(a());
  }

  int a() {
    return 1;
  }
}

class OverridableMethods34 {
  OverridableMethods34() {
    toString();
  }
}

class OverridableMethods35 {
  OverridableMethods35() {
    hashCode();
    this.equals(null);
    getClass();
  }
}

class OverridableMethods36 {
  OverridableMethods36() {
    unknown();
  }
}

class OverridableMethods37 {
  private OverridableMethods37() {
    a();
  }

  void a() {}
}

class OverridableMethods38 {
  OverridableMethods38() {
    if (x) {
      a();
    }
  }

  void a() {}
}

class OverridableMethods39 {
  OverridableMethods39() {
    b();
  }

  private void b() {
    b();
    a();
  }

  void a() {}
}

class OverridableMethods40 {
  OverridableMethods40() {
    a().b();
  }

  OverridableMethods40 a() {
    return this;
  }

  void b() {}
}

class OverridableMethods41 {
  OverridableMethods41() {
    a(this);
  }

  void a(OverridableMethods41 c) {}
}

class OverridableMethods42 {
  OverridableMethods42() {
    x.y(a());
  }

  int a() {
    return 1;
  }
}

class OverridableMethods43 {
  OverridableMethods43() {
    OverridableMethods43.this.a();
  }

  void a() {}
}

class OverridableMethods44 {
  OverridableMethods44() {
    (this).a();
  }

  void a() {}
}

class OverridableMethods45 {
  OverridableMethods45() {
    a(1, 2);
  }

  void a(int... i) {}
}

class OverridableMethods46 {
  OverridableMethods46() {
    a(null);
  }

  void a(Object i) {}

  void a(String i) {}
}

class OverridableMethods47 {
  OverridableMethods47() {
    b();
  }

  private void b() {
    Runnable r = () -> a();
  }

  void a() {}
}

class OverridableMethods48 {
  OverridableMethods48() {
    b();
    b();
  }

  private void b() {
    a();
  }

  void a() {}
}

class OverridableMethods49 {
  OverridableMethods49() {
    a();
    a();
  }

  void a() {}
}

class OverridableMethods50 {
  OverridableMethods50() {
    b();
  }

  private void b() {
    a();
    a();
  }

  void a() {}
}

class OverridableMethods51 {
  OverridableMethods51() {
    b();
  }

  private void b() {
    c();
    d();
  }

  private void c() {
    a();
  }

  private void d() {
    a();
  }

  void a() {}
}

abstract class OverridableMethods52 {
  OverridableMethods52() {
    a();
  }

  abstract void a();
}

class OverridableMethods53 {
  OverridableMethods53() {
    a();
  }

  native void a();
}

class OverridableMethods54 {
  OverridableMethods54() {
    a();
  }

  synchronized void a() {}
}

class OverridableMethods55 {
  OverridableMethods55() {
    a();
  }

  <T> void a() {}
}

class OverridableMethods56 {
  OverridableMethods56() {
    a();
  }

  @Override
  public String toString() {
    return "";
  }

  void a() {
    toString();
  }
}

class OverridableMethods57 {
  OverridableMethods57() {
    b();
  }

  private void b() {
    toString();
  }
}

class OverridableMethods58 {
  OverridableMethods58() {
    class L {
      void m() {
        a();
      }
    }
  }

  void a() {}
}

class OverridableMethods59 {
  OverridableMethods59() {
    for (int i = a(); ; ) {}
  }

  int a() {
    return 1;
  }
}

class OverridableMethods60 {
  OverridableMethods60() {
    new OverridableMethods60(1) {
      void a() {}
    };
  }

  OverridableMethods60(int i) {}

  void a() {}
}

class OverridableMethods61 {
  OverridableMethods61() {
    c.a();
  }

  OverridableMethods61 c;

  void a() {}
}

class OverridableMethods62 {
  OverridableMethods62() {
    try {
      a();
    } catch (E e) {
      a();
    }
  }

  void a() {}
}

class OverridableMethods63 {
  void m() {
    a();
  }

  void a() {}
}

class OverridableMethods64 {
  OverridableMethods64() {
    a();
  }

  void a() {
    b();
  }

  void b() {}
}

class OverridableMethods65 {
  OverridableMethods65() {
    b();
  }

  private void b() {
    throw new E(a());
  }

  String a() {
    return "";
  }
}

class OverridableMethods66 {
  OverridableMethods66(int i) {
    a(i, "s");
  }

  void a(int i, String s) {}
}

class OverridableMethods67 {
  OverridableMethods67(int i) {
    a(i, null);
  }

  void a(int i, Foo s) {}
}

class OverridableMethods68 {
  OverridableMethods68(java.util.List<String> l) {
    a(l);
  }

  void a(java.util.List<String> l) {}
}

final class OverridableMethods101 {
  OverridableMethods101() {
    a();
  }

  void a() {}
}

class OverridableMethods102 {
  static final class In {
    In() {
      a();
    }

    void a() {}
  }
}

class OverridableMethods103 {
  private OverridableMethods103() {
    a();
  }

  void a() {}
}

class OverridableMethods104 {
  private OverridableMethods104() {
    a();
  }

  void a() {}

  static class In extends OverridableMethods104 {}
}

enum OverridableMethods105 {
  A;

  OverridableMethods105() {
    a();
  }

  void a() {}
}

enum OverridableMethods106 {
  A {
    void a() {}
  };

  OverridableMethods106() {
    a();
  }

  void a() {}
}

record OverridableMethods107(int q) {
  OverridableMethods107 {
    a();
  }

  void a() {}
}

record OverridableMethods108(int q) {
  OverridableMethods108(int q) {
    this.q = q;
    a();
  }

  void a() {}
}

class OverridableMethods109 {
  void m() {
    class L {
      L() {
        a();
      }

      void a() {}
    }
  }
}

class OverridableMethods110 {
  Object o =
      new Object() {
        {
          a();
        }

        void a() {}
      };
}

class OverridableMethods111 extends OverridableMethods1 {
  OverridableMethods111() {
    a();
  }
}

class OverridableMethods112 extends OverridableMethods1 {
  OverridableMethods112() {
    b();
  }

  void b() {}
}

class OverridableMethods113 extends Unknown {
  OverridableMethods113() {
    a();
    b();
    toString();
  }

  void b() {}
}

class OverridableMethods114 extends Thread {
  OverridableMethods114() {
    start();
    setName("a");
    setDaemon(true);
    run();
  }
}

class OverridableMethods115 extends java.util.ArrayList<String> {
  OverridableMethods115() {
    add("a");
    size();
    clear();
  }
}

class OverridableMethods116 {
  private static class In {
    In() {
      a();
    }

    void a() {}
  }
}

class OverridableMethods117 {
  private class In {
    In() {
      a();
    }

    void a() {}
  }
}

class OverridableMethods118 {
  class In {
    In() {
      a();
      OverridableMethods118.this.a();
    }

    void b() {}
  }

  void a() {}
}

class OverridableMethods119 {
  static class In {
    private In() {
      a();
    }

    void a() {}
  }
}

class OverridableMethods120 extends Exception {
  OverridableMethods120() {
    getMessage();
    initCause(null);
    fillInStackTrace();
    addSuppressed(null);
  }
}

sealed class OverridableMethods121 permits OverridableMethods122 {
  OverridableMethods121() {
    a();
  }

  void a() {}
}

final class OverridableMethods122 extends OverridableMethods121 {
  OverridableMethods122() {
    a();
  }
}

class OverridableMethods123 extends OverridableMethods4 {
  OverridableMethods123() {
    a();
  }
}

class OverridableMethods124 extends javax.swing.JPanel {
  OverridableMethods124() {
    setLayout(null);
    add(this.toString(), null);
  }
}

class OverridableMethods125 {
  OverridableMethods125() {
    b();
  }

  private void b() {
    a(1);
  }

  void a(int i) {}

  void a(String i) {}
}

abstract class OverridableMethods126 {
  OverridableMethods126() {
    a();
  }

  abstract void a();
}

class OverridableMethods127 implements Q {
  OverridableMethods127() {
    q();
  }
}

interface Q {
  default void q() {}
}

class OverridableMethods128<T> {
  T t;

  OverridableMethods128(T t) {
    set(t);
  }

  void set(T t) {}
}

class OverridableMethods129 {
  OverridableMethods129() {
    a();
  }

  static final void a() {
    b();
  }

  static void b() {}
}
