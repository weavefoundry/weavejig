package com.example.smoke.lint.checkstyle;
@A
class AnnotatedLines {
  @A int a;
  @A
  int b;
  @A @B int c;
  @A @B
  int d;
  @A
  @B
  int e;
  @A
  @B int f;
  @A @B
  @C
  int g;
  @A
  @B @C
  int h;
  @A void i() { }
  @A void j() {
  }
  @A void k()
  { }
  @A void l() {
    x();
  }
  @A
  void m() {
    x();
  }
  @A int n =
    1;
  @A int o; int p;
  @A public int q;
  public @A int r;
  @A public
  int s;
  @A(x = 1,
    y = 2)
  int t;
  @A(x = 1,
    y = 2) int u;
  @A(x = 1,
    y = 2) @B
  int v;
  @A abstract void w(int a,
    int b);
  @A AnnotatedLines() { }
  @A AnnotatedLines() {
  }
  @A class X { }
  @A class Y {
  }
  @A enum Z { @A X, @B
    Y, @C Q { }, @D R {
    } }
  void aa() { @A int x; @A int y =
     1; @A class L { 
     } }
  void ab(@A int
    x) { }
  @A final
  @B int ac;
  final @A
  int ad;
  final @A @B
  int ae;
  final
  @A int af;
  @A final int ag;
  @A /* x */ int ah;
  @A // x
  int ai;
  @A

  int aj;
}
@A interface I1 { @A int X = 1; @A
  int Y = 1; @A void m(); }
@A record R1(@A int x) { @A R1 { } @A
R1(int y) { } }
@A @interface An { @A int x(); @A
  int y() default 1; @A int z() default
  1; }
@A
@B class Two { }
@A @B class Three { }
@A @B class Four {
}
