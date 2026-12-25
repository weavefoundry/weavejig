@A
package com.example.smoke.lint.checkstyle;
class AnnotatedDeclarations {
  @A @B
  @C int a;
  @A @B
  @C int b; int b2;
  @A int c,
    d;
  @A int e
  ;
  @A @B
  @C
  public int f;
  @A
  @B
  @C @D
  int g;
  @A({1,
    2})
  @B int h;
  @A
  @B
  @C int i;
  @A({1,
    2}) @B int j;
  /** x */ @A int k;
  @A int l; // x
  @A int m() { return 1; /*
   */ }
  int n; @A
  int o;
  @A /*
  */ int q;
  @A @B /*
  */ @C int r;
  @A({1,
     2}) @B({3,
     4}) @C
  int s;
  @A <T> void t() { }
  @A <T> void u() {
  }
  void v() { for (@A int x : y) {
     } try (@A R r = s; @A R z =
      1) { } catch (@A E e) { }
      if (x instanceof @A Foo f) { } foo((@A int lp) -> 
 1); }
}
