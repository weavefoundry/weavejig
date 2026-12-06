package com.example.smoke.lint.takeover;

import java.util.function.Supplier;

class ParenthesesOverLines {
  Object[] n = {
    1,
    (
        2)
  };
  int a = (
      3);
  int b = (
      a);
  int c = (
      a + 1);
  String d = (
      "s");
  int e(int x) {
    return (
        x);
  }
  int f(int x) {
    x = (
        x + 1);
    return (
        x + 1);
  }
  Object g = (
      null);
  Object h = (
      (Object)
      a);
  Object i = ((
      a));
  boolean j = (
      true) || (
      false);
}
class ParenthesesOverLines2 {
  int a;
  void f(int x, String s) {
    a = (
        x);
    a += (
        3);
    a = (
        g());
    a = ((
        x));
    s = (
        """
        t""");
    f((
        x), (
        s));
    Runnable r = () -> (
        g());
    int k = (
        x) + (
        3);
  }
  int g() { return 0; }
}

class ParenthesizedCalls {
  int x;
  int[] a;
  Supplier<Object> s1 = () -> (x);
  Supplier<Object> s2 = () -> (a[0]);
  Supplier<Object> s3 = () -> ((Object) x);
  Supplier<Object> s4 = () -> (x++);
  Supplier<Object> s5 = () -> (new Object());
  Supplier<Object> s6 = () -> (g(1));
  Supplier<Object> s7 = () -> ((g()));
  int b = (g());
  int c = (g(2));
  void f() {
    int d = (g());
    h((g()));
    if ((g()) > 0) { }
    while ((g())) { }
    return (g());
  }
  Object k = switch (x) { case 1 -> (g()); default -> (x); };
  int g(int... v) { return 0; }
  void h(Object o) { }
}
