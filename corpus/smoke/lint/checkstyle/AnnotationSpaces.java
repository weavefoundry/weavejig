@Deprecated()package com.example.smoke.lint.checkstyle;
@Deprecated
class AnnotationSpaces {
  @A()int a;
  @A(1)@B int b;
  @A()@B int c;
  @A() int d;
  @A()
  int e;
  @A()public int f;
  public @A()int g;
  @A({1})int h;
  void m(@A()int x, final @B(2)String y) { @A()int z; }
  @A(@B()) int i;
  @A({@B(), @C(1)}) int j;
  @A(x = @B(1), y = 2) int k;
  @A()/* x */int l;
  @A()// x
  int n;
  List<@A()String> o;
  @A() <T> void q() { }
  @A()<T> void r() { }
  <@A()T> void s() { }
  Object t = (@A()String) u;
  Object v = new @A()Foo();
  int @A()[] w;
  void z() throws @A()E { }
  @A()class In { }
  @A()enum En { @A()X, @B()Y }
  @A()@interface An { @A()int x(); }
  @A()interface If { }
  @A()record Re(@A()int x) { @A()Re { } }
  @A()AnnotationSpaces() { }
  @p.q.A()int ab;
  @A	int ac;
  @A()	int ad;
  Object ae = x instanceof @A()Foo f;
  class Af extends @A()Foo implements @B()Bar { }
  void ag() { try (@A()Foo f = x) { } catch (@A()E e) { } for (@A()int i : x) { } foo((@A()int l) -> 1); }
  @A(1)@B()@C int ah;
  java.util.@A()List ai;
}
