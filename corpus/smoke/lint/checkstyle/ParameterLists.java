package com.example.smoke.lint.checkstyle;
class ParameterLists {
  void a(int a, int b) { }
  void b(int a,
         int b) { }
  void c(int a,
          int b) { }
  void d(int a,
      int b) { }
  void e(int a, int b,
         int c) { }
  void f(int a, int b,
          int c) { }
  void g(int a, int b,
          int c, int d) { }
  void h(
          int a, int b,
          int c, int d) { }
  void i(
      int a, int b) { }
  void j(
      int a,
      int b) { }
  void k(
      int a) { }
  void l(
          int a) { }
  void m(List<A,
      B> a) { }
  void n(List<A,
      B> a, int b) { }
  void o(List<A,
      B> a, int b,
         int c) { }
  void p(int a,
          int b,
         int c) { }
  void q(int a,
         int b, int c) { }
  void r(int a, int b
         , int c) { }
  void s(final int a,
         @A int b) { }
  void t(@A
         int a,
         int b) { }
  public
  void u(int a,
          int b) { }
  @A
  void v(int a,
          int b) { }
  @A void w(int a,
          int b) { }
  ParameterLists(int a,
      int b) { }
  ParameterLists(int a,
          int b) { }
  <T> void x(int a,
          int b) { }
  void
      y(int a,
          int b) { }
  void
      z(int a,
              int b) { }
  void aa(ParameterLists this,
      int a) { }
  void ab(ParameterLists this, int a,
      int b) { }
  void ac(int a, // x
      int b) { }
  void ad(int a,
      int... b) { }
  void ae(int a,

          int b) { }
  void af(int a, int b
  ) { }
  void ag(
      int a, int b
  ) { }
  void ah(
      int a
  ) { }
  void ai(int a, int b)
      throws E { }
	void aj(int a,
			int b) { }
	void ak(int a,
	        int b) { }
	void al(int a,
	    int b) { }
  void am(int a, int b, int c,
          int d,
          int e) { }
  void an(int a, int b,
      int c, int d,
          int e) { }
  void ao(int a, int b,
      int c,
      int d) { }
  void ap(int a,
      int b,
      int c, int d,
      int e) { }
  void aq() { }
  void ar(
  ) { }
  Object o = (int a,
     int b) -> 1;
  void as(/* x */ int a,
                  int b) { }
  void at(/* x */ int a,
          int b) { }
  void au(
          int a,
          int b,
          int c) { }
  void av(
            int a,
            int b,
            int c) { }
  void aw(
            int a, int d,
            int b,
            int c) { }
}
record ORR(int a,
  int b) { }
interface OI { void a(int a,
   int b); 
}
