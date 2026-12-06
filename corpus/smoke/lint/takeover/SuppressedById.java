package com.example.smoke.lint.takeover;

/** A. */
public class SuppressedById {
  /** B. */
  private static class B {
    /** C. */
    public static class C {
      /** Adds. */
      public int m(int k) { return k; }
      /** D. */
      protected static class D {
        /** Adds. */
        public int m(int k) { return k; }
        /** Adds. */
        protected int p(int k) { return k; }
      }
    }
    /** I. */
    interface I {
      /** Adds. */
      int m(int k);
      /** J. */
      interface J {
        /** Adds. */
        int m(int k);
      }
      /** K. */
      class K {
        /** Adds. */
        public int m(int k) { return k; }
      }
    }
  }
  /** I2. */
  interface I2 {
    /** Adds. */
    int m(int k);
    /** K. */
    class K {
      /** Adds. */
      public int m(int k) { return k; }
    }
    /** E. */
    enum E {
      A;
      /** Adds. */
      public int m(int k) { return k; }
    }
  }
  /** E2. */
  protected enum E2 {
    A {
      /** Adds. */
      public int m(int k) { return k; }
    };
    /** Adds. */
    public int m(int k) { return k; }
    /** Adds. */
    E2() {}
  }
  /** Ann. */
  public @interface Ann {
    /** Adds. */
    int v();
  }
}
