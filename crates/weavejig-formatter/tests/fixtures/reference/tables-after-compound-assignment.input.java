class A {
  void f() {
    x += f(aaa, bbb,
           ccc, ddd);
    x -= f(aaa, bbb,
           ccc, ddd);
    x >>= f(aaa, bbb,
           ccc, ddd);
    x[0] = f(aaa, bbb,
           ccc, ddd);
    x += g(f(aaa, bbb,
           ccc, ddd));
    x += g().f(aaa, bbb,
           ccc, ddd);
    x += (f(aaa, bbb,
           ccc, ddd));
    x += 1 + f(aaa, bbb,
           ccc, ddd);
    x += f(() -> { 
        f(aaa, bbb,
           ccc, ddd); });
    x += new A() { int a = 
        f(aaa, bbb,
           ccc, ddd);
        void f() { 
        f(aaa, bbb,
           ccc, ddd); } }; 
    x += new int[][] { {1, 2},
                       {3, 4} };
    x = 1 + f(aaa, bbb,
           ccc, ddd);
    int x = f(aaa, bbb,
           ccc, ddd);
    return f(aaa, bbb,
           ccc, ddd);
  }
}
