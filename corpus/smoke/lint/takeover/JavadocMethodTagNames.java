package com.example.smoke.lint.takeover;

/** T. */
public record JavadocMethodTagNames(int a) {
  /** Adds. */
  public Object o(int k) {
    return new Object() {
      /** Adds. */
      public int m(int k) { return k; }
    };
  }
  /** E. */
  public enum E {
    A;
    /** Adds. */
    public int m(int k) { return k; }
  }
}
