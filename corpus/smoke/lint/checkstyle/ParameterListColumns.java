package com.example.smoke.lint.checkstyle;
class ParameterListColumns {
  public
      void a(int a,
          int b) { }
  public
      void b(int a,
              int b) { }
  @A
      void c(int a,
          int b) { }
      public
  void d(int a,
          int b) { }
      public
  void e(int a,
              int b) { }
  void f(int a, List<A,
      B> b) { }
  void g(int a, int
      b) { }
  void h(int a, @A
      int b) { }
  { } public void i(int a,
          int b) { }
  { } public void j(int a,
              int b) { }
  /* x */ void k(int a,
          int b) { }
  /* x */ void l(int a,
                  int b) { }
	void m(int a,
	       int b) { }
  void n(ParameterListColumns this,
         int b) { }
  void o(ParameterListColumns this, int c,
         int b) { }
  void p(int a,
    /* x */ int b) { }
  void q(int a,
 /* x */ int b) { }
  void r(int a,
  /*x*/   int b) { }
  <T>
      void s(int a,
          int b) { }
  void t(int a, int b,
          int c
              , int d) { }
  void u(int a
          , int c
          , int d) { }
}
