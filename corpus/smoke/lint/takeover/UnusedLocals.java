package com.example.smoke.lint.takeover;

import java.io.*;
class UnusedLocals {
  void a(Object o, int[] arr, java.util.List<String> list) throws Exception {
    try (Reader r = open()) {
    }
    try (Reader r1 = open(); Reader r2 = open()) {
      r1.read();
    }
    if (o instanceof String s) {
    }
    switch (o) {
      case Integer i -> {}
      default -> {}
    }
    for (int i = 0; ; ) { break; }
    for (int j = 0, k = 1; j < 3; j++) { }
    for (String each : list) { }
    int a = 1;
    a = 2;
    int b = 1;
    b++;
    int c = 1;
    c += 2;
    int d = 1;
    d = d + 1;
    int e;
    int f = 1, g = 2;
    use(g);
    int h = 1;
    Runnable run = () -> use(h);
    int[] arr2 = new int[1];
    arr2[0] = 1;
    int m = 0;
    arr[m++] = 1;
    int n = 0;
    --n;
    int p = 0;
    use(p = 3);
    int q = 0;
    int w = (q = 3);
    Object anon = new Object() { int z = 1; void f() { int inner = 2; } };
    class Local { void f() { int deep = 1; } }
    int t = 0;
    t = t;
    int u = 0;
    u = u++;
    int v = 0;
    this.v = v;
    int x1 = 0;
    new UnusedLocals().x1 = 1;
    int y1 = 0;
    UnusedLocals.this.y1 = 2;
    String str = "";
    str.length();
    int last = 0;
    last = last + 1;
  }
  int v, x1, y1;
  void b() {
    int v = 1;
    Object o = new Object() { int f() { return v; } };
    int x1 = 2;
    class L { int x1; int g() { return x1; } }
    int y1 = 3;
    Runnable r = () -> { int y2 = y1; };
    r.run();
  }
  Object c = new Object() { void f() { int inField = 1; } };
  static { int inInit = 1; }
  { int inInst = 1; }
  UnusedLocals() { int inCtor = 1; }
  java.util.function.IntSupplier s = () -> { int inLambda = 1; return 2; };
  Reader open() { return null; }
  void use(int x) {}
}
