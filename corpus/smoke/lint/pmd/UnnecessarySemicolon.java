class UnnecessarySemicolon {
  enum Q3 { A; }
  enum Q4 { A, B; }
  enum Q5 { A; int f; }
  enum Q6 { ; }
  enum Q7 { ; int f; }
  enum Q8 { A; ; int f; }
  enum Q9 { A;; }
  void n(boolean b) {
    if (b) ;
    if (b) {} else ;
    while (b) ;
    do ; while (b);
    lab: ;
    switch (1) { case 1: ; }
    switch (1) { case 1 -> {} }
    { ; }
    try (java.io.Closeable c = null;) { } catch (Exception e) { ; }
    Runnable r = () -> { ; };
    for (int i : new int[0]) ;
  }
  class In { };
  interface J { void m(); ; }
  record R(int a) { ; }
  @interface An { ; }
  static { ; }
  private UnnecessarySemicolon(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j) {}
  private void pm(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j) {}
  UnnecessarySemicolon(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j, int k) {}
  void lam() { F f = (a, b, c, d, e, f2, g, h, i, j) -> 1; }
  record Big(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j) {}
}
