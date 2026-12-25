package com.example.smoke.lint.checkstyle;
class ParameterListLines {
  void a(
            int a,
          int b) { }
  void b(
          int a,
            int b) { }
  void c(
        int a, int b,
          int c) { }
  void d(
        int a,
        int b, int c) { }
  { } void e(int a,
          int b) { }
  { } void f(int a,
              int b) { }
  void g(int a) { }
  void h(int a,
          @A
          int b,
          final
              int c) { }
  void i(int a, List<A,
        B> b,
          int c) { }
  void j(int a, List<A,
        B> b, int c) { }
  void k(int
     a, int b) { }
}
