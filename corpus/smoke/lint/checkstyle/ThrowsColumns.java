package com.example.smoke.lint.checkstyle;
class ThrowsColumns {
  public
      void a(int a,
                 int b)
          throws E { }
  public
      void b(int a,
                 int b)
              throws E { }
  { } void c(int a,
                 int b)
          throws E { }
  { } void d(int a,
                 int b)
              throws E { }
	void e(int a,
	    int b)
	        throws E { }
	void f(int a,
	    int b)
	            throws E { }
	void g(int a,
			int b)
			throws E { }
	void h(int a,
			int b)
		throws E { }
	void i(int a,
			int b)
				throws E { }
      public
  void j(int a,
                 int b)
          throws E { }
      public
  void k(int a,
                 int b)
              throws E { }
  void l(int a,
      int b)
      // x
              throws E { }
  void m(int a,
      int b)
         // x
                 throws E { }
  void n(int a,
      int b)

              throws E { }
  void o(int a,
      int b)

        throws E { }
  void p(int a,
	int b)
	        throws E { }
  void q(int a,
	int b)
                throws E { }
  void r(int a, int b
  )
      throws E { }
  void s(
  )
      throws E { }
  void t(
  ) throws E { }
  void u(
      int a) /*
      */ throws E { }
  int v(int a,
      int b)[]
      throws E { }
  int w(int a,
      int b)[] throws E { }
}
