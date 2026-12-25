package pmd;

/** Probes for the rule AvoidReassigningCatchVariables. */
class CatchVariables {
  Exception e;

  void m() {
    try {
      f();
    } catch (Exception e) {
      e = new E();
    }
    try {
      f();
    } catch (Exception e) {
      e = new E();
      e = null;
    }
    try {
      f();
    } catch (Exception e) {
      this.e = new E();
    }
    try {
      f();
    } catch (Exception e) {
      (e) = new E();
    }
    try {
      f();
    } catch (Exception e) {
      e += 1;
    }
    try {
      f();
    } catch (Exception e) {
      e++;
    }
    try {
      f();
    } catch (Exception e) {
      x.y(e = null);
    }
    try {
      f();
    } catch (Exception e) {
      e.x = 1;
    }
    try {
      f();
    } catch (Exception e) {
      new Object() {
        Exception e;

        void q() {
          e = null;
        }
      };
    }
    try {
      f();
    } catch (Exception e) {
      try {
        g();
      } catch (Exception e2) {
        e = e2;
      }
    }
    try {
      f();
    } catch (A | B e) {
      e = null;
    }
    try {
      f();
    } catch (Exception e) {
      Runnable r =
          () -> {
            e = null;
          };
    }
    try {
      f();
    } catch (Exception e) {
    } finally {
      e = null;
    }
    e = null;
  }
}
