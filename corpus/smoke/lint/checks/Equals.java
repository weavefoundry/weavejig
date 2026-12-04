package com.example.smoke.lint.checks;

import java.util.Objects;

public class Equals {
  String s; static final String K = "k";
  void eq(String a, Object o, Equals other) {
    boolean b;
    b = a.equals("x");
    b = "x".equals(a);
    b = a.equalsIgnoreCase("x");
    b = a.equals(K);
    b = a.equals("x" + "y");
    b = a.equals("x" + a);
    b = a.equals(null);
    b = s.equals("x");
    b = this.s.equals("x");
    b = other.s.equals("x");
    b = a.trim().equals("x");
    b = (a).equals("x");
    b = a.equals(("x"));
    b = o.equals("x");
    b = equals("x");
    b = this.equals("x");
    b = super.equals("x");
    b = Objects.equals(a, "x");
    b = a.equals("x", 1);
    b = a.equals(1);
    b = a.equals('c');
    b = a.equals("""
        text""");
    b = getS().equals("x");
    b = a.contentEquals("x");
    b = !a.equals("x") && a.equals(K + "x");
    String local = "l";
    b = local.equals("x");
    b = Equals.K.equals("x");
    b = K.equals("x");
    b = new String("q").equals("x");
    b = a.equals(b ? "x" : "y");
    b = a.equals((String) "x");
    Runnable r = () -> { boolean c = a.equals("x"); };
    b = arr[0].equals("x");
  }
  String[] arr; String getS() { return s; }

  int cond(int a) {
    int x = a > 0 ? 1 : 2;
    return a > 0 ? x : (a < 0 ? -x : 0);
  }

  void over() {}
  void other() {}
  void over(int a) {}
  void over(int a, int b) {}
  void third() {}
  void other(int a) {}
  static void over(String s) {}
  Equals() {}
  void between() {}
  Equals(int a) {}
  Equals(int a, int b) {}
  int field;
  Equals(String s) {}
  class Inner {
    void a() {}
    void b() {}
    void a(int x) {}
    Inner() {}
    int f;
    Inner(int x) {}
  }
  interface I { void a(); void b(); void a(int x); }
  enum E { X; void a() {} void b() {} void a(int x) {} E() {} int f; E(int x) {} }
  record R(int v) { R {} void a() {} R(int a, int b) { this(a); } }
  Object anon = new Object() { void a() {} void b() {} void a(int x) {} };
}
