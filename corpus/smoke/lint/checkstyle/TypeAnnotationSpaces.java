package com.example.smoke.lint.checkstyle;
class TypeAnnotationSpaces<T extends @A()Foo, U extends @A()B & @C()D> {
  List<@A()@B()String> a;
  List<@A()@B() String> b;
  List<@A() @B()String> c;
  List<@A(1)String> c2;
  List<@A/* x */String> d;
  List<@A()/* x */String> e;
  List<? extends @A()Foo> f;
  List<@A()?> g;
  void h(int @A()[] y, @A()TypeAnnotationSpaces<T, U> this2) { }
  void i(@A()TypeAnnotationSpaces<T, U> this) { }
  Object j = new int @A()[3];
  Object m = (@A()Foo & @B()Bar) x;
  int n[] @A()[];
  @A()int @B()[] o;
  int @A[] p;
  void r(int @A()... x) { } void r2(int @A()@B[]... y) { }
  void s() { @A()int a; for (final @A()int i = 0; ; ) { } }
  Object t = switch (x) { case @A()Foo u -> 1; case P(@A()int v) -> 1; default -> 2; };
  p.@A()Foo.@B()Bar w;
  <@A()@B(1)X extends @C()Y> void z() throws @A()@B()E, @C()F { }
  @interface An { @A()int x() default 1; B y() default @B(); }
  TypeAnnotationSpaces() { new @A()Foo() { }; new <String>@A()Foo(); }
  List<@A(")")
    String> e2;
  List<@A("(")String> e3;
  List<@p.A()String> e4;
}
enum WE { @A()A, @A()
  B, @A()@B()C { }, @A@B D(1), @C/* */E }
record WR(@A()int a, @A()@B()int b, @A int[] c) { }
interface WI extends @A()Foo, @B()Bar { }
