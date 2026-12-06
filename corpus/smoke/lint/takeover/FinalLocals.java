package com.example.smoke.lint.takeover;

import java.util.List;

abstract class FinalLocals {
  int field;
  abstract void abs(int a1);
  native void nat(int n1);
  FinalLocals(int c1, int c2) { c2 = 1; }
  void m(int p1, int p2, final int p3, int... p4) {
    p2 = 2;
    Runnable r = () -> {};
    java.util.function.IntUnaryOperator f = (x) -> x + 1;
    java.util.function.IntUnaryOperator g = (int y) -> y + 1;
    java.util.function.IntBinaryOperator h = (v, w) -> { w = 1; return v; };
    try {
      int t1 = 1;
    } catch (RuntimeException e1) {
      int t2 = 2;
    } catch (Error | Exception e2) {
      e2 = null;
    } finally {
      int t3;
      t3 = 1;
    }
    for (int i = 0; i < 3; i++) {
      int inBody;
      inBody = i;
      int inBody2 = i;
    }
    for (String s : List.of("a")) {}
    for (String s2 : List.of("a")) { s2 = ""; }
    for (final String s3 : List.of("a")) {}
    while (p1 > 0) {
      int w1;
      w1 = 1;
      int w2;
      if (p1 > 2) { w2 = 1; } else { w2 = 2; }
      int w3;
      if (p1 > 2) { w3 = 1; }
      w3 = 3;
    }
    int sw;
    switch (p1) {
      case 1: sw = 1; break;
      case 2: sw = 2; break;
      default: sw = 3;
    }
    int sw2;
    switch (p1) {
      case 1: sw2 = 1;
      case 2: sw2 = 2; break;
      default: sw2 = 3;
    }
    int sw3;
    switch (p1) {
      case 1 -> sw3 = 1;
      case 2 -> { sw3 = 2; }
      default -> sw3 = 3;
    }
    int sw4 = switch (p1) { case 1 -> 1; default -> 2; };
    int tern;
    int unused = p1 > 0 ? (tern = 1) : (tern = 2);
    int inc = 0;
    inc++;
    int comp = 0;
    comp += 1;
    int inAnon;
    int inLambda;
    Runnable r2 = () -> { int l1 = 1; int l2; l2 = 2; };
    Object o = new Object() { int af = 1; void am(int ap) { int al = 1; } };
    int tr;
    try { tr = 1; } catch (RuntimeException e) { tr = 2; }
    int tr2;
    try { tr2 = 1; } finally { }
    int tr3;
    try { } finally { tr3 = 1; }
    int nested;
    if (p1 > 0) { if (p1 > 1) { nested = 1; } else { nested = 2; } } else { nested = 3; }
    int twice;
    twice = 1;
    twice = 2;
    int seq;
    if (p1 > 0) { seq = 1; }
    if (p1 > 1) { seq = 2; }
    int _unnamed = 1;
    var v1 = 1;
    int a = 1, b = 2;
    b = 3;
    int arr[] = new int[1];
    arr[0] = 1;
    int shadow = 1;
    { int block = 1; }
    synchronized (this) { int sy = 1; }
    do { int dw = 1; } while (p1 > 5);
    label: { int lb = 1; }
    if (o instanceof String str) { }
    try (java.io.InputStream in = null; java.io.InputStream in2 = in) { } catch (Exception e) { }
    int ret;
    if (p1 > 0) { ret = 1; return; }
    ret = 2;
    int thr;
    if (p1 > 0) { thr = 1; throw new RuntimeException(); }
    thr = 2;
  }
  static { int si = 1; }
  { int ii = 1; }
  interface I { void im(int ip); default void dm(int dp) {} static void sm(int sp) {} }
  record R(int rc) { R { int cc = 1; } R(int x, int y) { this(x); } }
  enum E { A; E() { int ec = 1; } void em(int ep) {} }
}
