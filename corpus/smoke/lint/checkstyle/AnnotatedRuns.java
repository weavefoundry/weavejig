package com.example.smoke.lint.checkstyle;
class AnnotatedRuns {
  @A(x = 1,
     y = 2) int u() {
  }
  @A(x = 1,
     y = 2) final int v =
     1;
  @A({1,
     2}) @B @C int w;
  @A({1,
     2}) @B @C
     int x;
  @A @B({1,
     2}) int y;
  @A @B({1,
     2})
     int z;
  @A({1,
     2}) /*
     */ int aa;
  @A @B /*
     */ int ab() {
     }
  @A(x = 1,
     y = 2) int ac; int ad() {
     }
  int ae; @A int af, ag;
  @A int ah, 
     ai, aj;
  @A int
     ak, al;
  @A int am = 1, an = 
     2;
  @A int ao = 
     1, ap = 2;
}
enum Q {
  @A X, @B Y {
  }, @A
  @B Z(1), @A W(
   1), @C V {
   } }
