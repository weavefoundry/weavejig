package com.example.smoke.lint.takeover;

class UnusedLocalsMore {
  void a() {
    int f = 1, g = 2;
    use(g);
  }
  void b() {
    int f = 1, g = 2;
    use(f);
  }
  void c() {
    int f, g;
    g = 1;
    use(g);
  }
  void d() {
    int f = 1, g = 2, h = 3;
    use(h);
  }
  void e() {
    int f = 1, g = f, h = 3;
  }
  void f1() {
    int f = 1,
        g = 2;
    use(g);
  }
  void g1() {
    int c = 1;
    c -= 2;
    int d = 1;
    d <<= 2;
    int e = 1;
    e++;
    e--;
    ++e;
    int f = 1;
    use(f++);
    int g = 1;
    int h = g++;
    use(h);
    int i = 0;
    i = i++;
    int j = 0;
    j = (j);
    int k = 0;
    k = -k;
    int m = 0;
    for (;; m++) { break; }
    int n = 0;
    while (n++ < 3) { }
    int o = 0;
    o++; o++;
    int p = 0;
    (p)++;
    int q = 0;
    Object x = (Object) q++;
    int r = 0;
    if (true) r++;
    int s = 0;
    Runnable rr = () -> s++;
    rr.run();
  }
  Object open() { return null; }
  void use(int x) {}
}
