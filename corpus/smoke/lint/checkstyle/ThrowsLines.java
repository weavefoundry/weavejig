package com.example.smoke.lint.checkstyle;
class ThrowsLines {
  void a(int a) throws E { }
  void b(int a,
      int b) throws E { }
  void c(int a,
      int b)
      throws E { }
  void d(int a,
      int b)
          throws E { }
  void e(int a,
          int b)
          throws E { }
  void f(int a,
         int b)
                 throws E { }
  void g(int a)
      throws E { }
  void h(
      int a) throws E { }
  void i(
      int a
  ) throws E { }
  void j(
      int a
  )
          throws E { }
  void k() throws
      E { }
  void l(int a,
      int b) throws
      E { }
  void m(int a,
      int b
      ) throws E { }
  public
  void n(int a,
      int b)
          throws E { }
  @A
  void o(int a,
      int b)
          throws E { }
  @A void p(int a,
      int b)
          throws E { }
  <T>
      void q(int a,
        int b)
          throws E { }
  void r(int a,
      int b) // x
          throws E { }
  void s(int a,
      int b)
      // x
          throws E { }
  void t(int a,
      int b)
              throws E { }
  void u(int a,
      int b)

          throws E { }
  void v(int a, int b
      , int c)
            throws E { }
  void w(int a, int b
      , int c)
      /* x */  throws E { }
  void x(int a, int b
  ) { }
  void y(List<A,
      B> a) throws E { }
  void z(int a)[
      ] throws E { }
  ThrowsLines(int a,
      int b) throws E { }
  ThrowsLines(int a,
      int b)
          throws E { }
  abstract void aa(int a,
      int b) throws E;
  void
      ab(int a, int b) throws E { }
  void
      ac(int a, int b)
          throws E { }
  void ad
      (int a, int b) throws E { }
  void ae(int a,
      int b)
	throws E { }
  void af(int a,
	int b)
		throws E { }
  void ag(int a,
      int b) throws E,
      F { }
  void ah(int a,
          int b)
                  throws E { }
    void ai(int a,
            int b)
            throws E { }
    void aj(int a,
            int b)
              throws E { }
}
