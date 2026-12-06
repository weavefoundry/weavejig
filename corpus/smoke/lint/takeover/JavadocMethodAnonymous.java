package com.example.smoke.lint.takeover;

/** T3. */
public class JavadocMethodAnonymous {
  /** N2. */
  private record N2(int a) {
    /** Adds. */
    public int m(int k) { return k; }
  }
  /** N3. */
  public record N3(int a) {
    /** Adds. */
    public int m(int k) { return k; }
    /** NN. */
    private record NN(int a) {
      /** Adds. */
      public int m(int k) { return k; }
      /** C. */
      public static class C {
        /** Adds. */
        public int m(int k) { return k; }
      }
    }
  }
  /** N5. */
  record N5(int a) {
    /** Adds. */
    public int m(int k) { return k; }
  }
  /** C2. */
  private static class C2 {
    /** Adds. */
    public int m(int k) { return k; }
    /** R. */
    public record R(int a) {
      /** Adds. */
      public int m(int k) { return k; }
    }
  }
  /** Adds. */
  public Object o(int k) {
    return new Object() {
      /** Adds. */
      public int m(int k) { return k; }
    };
  }
}
