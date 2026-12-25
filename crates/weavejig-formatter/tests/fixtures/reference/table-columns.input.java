class A {
  void f() {
    x += f(aaa, bbb,
         ccc, dm2);
    x += f(aaa, bbb,
          ccc, dm1);
    x += f(aaa, bbb,
           ccc, dp0);
    x += f(aaa, bbb,
            ccc, dp1);
    x >>= f(aaa, bbb,
          ccc, dm2);
    x >>= f(aaa, bbb,
           ccc, dm1);
    x >>= f(aaa, bbb,
            ccc, dp0);
    x >>= f(aaa, bbb,
             ccc, dp1);
    x[0] = f(aaa, bbb,
           ccc, dm2);
    x[0] = f(aaa, bbb,
            ccc, dm1);
    x[0] = f(aaa, bbb,
             ccc, dp0);
    x[0] = f(aaa, bbb,
              ccc, dp1);
    x += g(f(aaa, bbb,
           ccc, dm2));
    x += g(f(aaa, bbb,
            ccc, dm1));
    x += g(f(aaa, bbb,
             ccc, dp0));
    x += g(f(aaa, bbb,
              ccc, dp1));
    x += (f(aaa, bbb,
          ccc, dm2));
    x += (f(aaa, bbb,
           ccc, dm1));
    x += (f(aaa, bbb,
            ccc, dp0));
    x += (f(aaa, bbb,
             ccc, dp1));
    x += 1 + f(aaa, bbb,
             ccc, dm2);
    x += 1 + f(aaa, bbb,
              ccc, dm1);
    x += 1 + f(aaa, bbb,
               ccc, dp0);
    x += 1 + f(aaa, bbb,
                ccc, dp1);
    x = 1 + f(aaa, bbb,
            ccc, dm2);
    x = 1 + f(aaa, bbb,
             ccc, dm1);
    x = 1 + f(aaa, bbb,
              ccc, dp0);
    x = 1 + f(aaa, bbb,
               ccc, dp1);
    return f(aaa, bbb,
           ccc, dm2);
    return f(aaa, bbb,
            ccc, dm1);
    return f(aaa, bbb,
             ccc, dp0);
    return f(aaa, bbb,
              ccc, dp1);
    x += y.f(aaa, bbb,
           ccc, dm2);
    x += y.f(aaa, bbb,
            ccc, dm1);
    x += y.f(aaa, bbb,
             ccc, dp0);
    x += y.f(aaa, bbb,
              ccc, dp1);
    x += new A().f(aaa, bbb,
                 ccc, dm2);
    x += new A().f(aaa, bbb,
                  ccc, dm1);
    x += new A().f(aaa, bbb,
                   ccc, dp0);
    x += new A().f(aaa, bbb,
                    ccc, dp1);
    x += y().f(aaa, bbb,
             ccc, dm2);
    x += y().f(aaa, bbb,
              ccc, dm1);
    x += y().f(aaa, bbb,
               ccc, dp0);
    x += y().f(aaa, bbb,
                ccc, dp1);
    x += f(() -> {
      f(aaa, bbb,
        ccc, d);
    });
    x += g(
      f(aaa, bbb,
        ccc, d));
    x +=
      f(aaa, bbb,
        ccc, d);
  }
}
