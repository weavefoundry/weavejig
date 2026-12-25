package pmd;

import static java.lang.System.exit;

/** Probes for the rule DoNotTerminateVM. */
class DoNotTerminate1 {
  void m() {
    System.exit(0);
    java.lang.System.exit(1);
    exit(2);
    Runtime.getRuntime().exit(3);
    Runtime.getRuntime().halt(4);
    java.lang.Runtime.getRuntime().halt(5);
  }

  void n() {
    Runtime r = Runtime.getRuntime();
    r.exit(1);
    r.halt(1);
    Runtime q;
    q.exit(2);
    (r).exit(3);
    foo().exit(3);
    this.exit(4);
    exit(1, 2);
    System.exit(1, 2);
    System.exit();
  }

  Runnable a = () -> System.exit(1);
  Runnable b = System::exit;
  java.util.function.IntConsumer c = System::exit;

  static {
    System.exit(0);
  }

  DoNotTerminate1() {
    System.exit(0);
  }

  {
    System.exit(0);
  }

  void main(String[] args) {
    System.exit(0);
  }

  void o(Runtime p) {
    p.exit(1);
    var v = Runtime.getRuntime();
    v.exit(1);
    ((Runtime) o).exit(1);
    System.exit("a");
    Runtime.exit(2);
  }

  int f = g(System.exit(1));

  void p() {
    Runtime.getRuntime().exit(0);
    Runtime.getRuntime().addShutdownHook(new Thread(() -> System.exit(1)));
  }

  static void q(String[] args) {
    System.exit(0);
  }

  public static int main(String[] args) {
    System.exit(0);
    return 1;
  }

  public static void main(String a) {
    System.exit(0);
  }
}

class DoNotTerminate2 {
  public static void main(String[] args) {
    System.exit(0);
    Runnable r = () -> System.exit(2);
    new Object() {
      void m() {
        System.exit(3);
      }
    };
  }
}

class DoNotTerminate3 {
  static void main(String[] args) {
    System.exit(0);
  }
}

class DoNotTerminate4 {
  public void main(String[] args) {
    System.exit(0);
  }
}

class DoNotTerminate5 {
  public static void main(String... args) {
    System.exit(0);
  }
}

class DoNotTerminate6 {
  public static void main() {
    System.exit(0);
  }
}

class DoNotTerminate7 {
  void main() {
    System.exit(0);
  }
}

class DoNotTerminate8 {
  public static final void main(final String[] args) throws E {
    if (a) {
      System.exit(0);
    }
    Runtime.getRuntime().halt(1);
  }
}

class DoNotTerminate9 {
  public static void main(String args[]) {
    System.exit(0);
  }
}

class DoNotTerminate10 {
  protected static void main(String[] args) {
    System.exit(0);
  }
}

interface DoNotTerminate11 {
  static void main(String[] args) {
    System.exit(0);
  }
}

interface DoNotTerminate12 {
  public static void main(String[] args) {
    System.exit(0);
  }
}

class DoNotTerminate13 {
  static class In {
    public static void main(String[] args) {
      System.exit(0);
    }
  }
}
