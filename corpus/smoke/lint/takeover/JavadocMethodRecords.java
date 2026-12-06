package com.example.smoke.lint.takeover;

/** T1. */
public record JavadocMethodRecords(int a) {
  /** Adds. */
  public int m(int k) { return k; }
  /** Adds. */
  int n(int k) { return k; }
  /** Adds. */
  private int o(int k) { return k; }
  /** Adds. */
  protected int q(int k) { return k; }
  /** N. */
  public record N(int a) {
    /** Adds. */
    public int m(int k) { return k; }
  }
}
