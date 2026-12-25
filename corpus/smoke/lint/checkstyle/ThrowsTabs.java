package com.example.smoke.lint.checkstyle;
class ThrowsTabs {
	void a(int a,
			int b)
				throws E { }
	void b(int a,
			int b)
			        throws E { }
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
  void g(int a,
	int b)
		throws E { }
	void h(int a,
	 int b)
		 throws E { }
	void i(int a,
	 int b)
                 throws E { }
	void j(int a,
	 int b)
	         throws E { }
	void k(int a,
  	 int b)
                 throws E { }
  void l(int a,

      int b)

         throws E { }
  void m(int a,
      int b)

         // foo

                 throws E { }
}
