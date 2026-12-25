package com.example.smoke.lint.checkstyle;
public class PatternAssignments {
  void a(Object o) { if (o instanceof String s) { } foo(); int x = 1; s = ""; }
  void b(Object o) { if (o instanceof String s) { } foo(); bar(); s = ""; }
  void c(Object o) { if (o instanceof String s) { } foo(); if (q) { } bar(); s = ""; }
  void d(Object o) { if (o instanceof String s) { } foo(); ; s = ""; }
  void e(Object o) { if (o instanceof String s) { } foo(); for (;;) { } s = ""; }
  void g(Object o) { if (o instanceof String s) { } ; ; s = ""; }
  void i(Object o) { if (o instanceof String s) { } s = ""; s = "a"; }
  void j(Object o) { if (o instanceof String s) { } i++; s = ""; }
  void k(Object o) { if (o instanceof String s) { } i = 1; s = ""; }
  void l(Object o) { if (o instanceof String s) { } { foo(); } s = ""; }
}
