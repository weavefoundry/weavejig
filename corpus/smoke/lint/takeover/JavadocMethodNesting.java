package com.example.smoke.lint.takeover;

/** T1. */
record T1(int a) {
  /** Adds. */
  public int m(int k) { return k; }
}
/** T2. */
record T2() {
  /** Adds. */
  public int m(int k) { return k; }
  /** Adds. */
  int n(int k) { return k; }
  /** Adds. */
  private int o(int k) { return k; }
  /** Adds. */
  protected int q(int k) { return k; }
}
/** T3. */
class T3 {
  /** Adds. */
  public int m(int k) { return k; }
  /** N. */
  record N(int a) {
    /** Adds. */
    public int m(int k) { return k; }
    /** Adds. */
    int n(int k) { return k; }
  }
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
    public record NN(int a) {
      /** Adds. */
      public int m(int k) { return k; }
    }
  }
  /** N4. */
  protected record N4(int a) {
    /** Adds. */
    public int m(int k) { return k; }
    /** Adds. */
    protected int q(int k) { return k; }
  }
}
/** T4. */
enum T4 {
  A;
  /** Adds. */
  public int m(int k) { return k; }
  /** N. */
  record N(int a) {
    /** Adds. */
    public int m(int k) { return k; }
  }
}
/** T5. */
interface T5 {
  /** Adds. */
  int m(int k);
  /** N. */
  record N(int a) {
    /** Adds. */
    public int m(int k) { return k; }
  }
}
