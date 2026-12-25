package com.example.smoke.lint.checkstyle;
class ClassHeadersFitting {
  public
  class A
      extends B { }
  @A
  public static final class Baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      extends Bbbbbbbbbbbbbbbbbbbbbbbbbb { }
  public static final
  class Baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      extends Bbbbbbbbbbbbbbbbbbbbbbbbbb { }
  class Caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      extends Bbbbbbbbbbbbbbbbb
  { }
  class Caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      extends Bbbbbbbbbbbbbbbbb
  { }
  class Caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      extends Bbbbbbbbbbbbbbbbb
  { }
  class D

      extends B { }
  class E // x
      extends B { }
  int x; class F
      extends B { }
  int xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx; class G
      extends B { }
  void m() { class H
      extends B { } }
}
@interface I
{ }
@interface
  J { }
enum
  K { X }
@A class L
  <T> { }
