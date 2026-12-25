package com.example.smoke.lint.checkstyle;
@A public class AnnotationLines {
  @A int a1;
  @A
  int a2;
  @A @B int a3;
  @A
  @B int a4;
  @A @B
  int a5;
  @A({1,
    2}) int a6;
  @A({1,
    2})
  int a7;
  public @A int a8;
  public @A
  int a9;
  public
  @A int b1;
  @A public
  int b2;
  @A /* c */
  int b3;
  @A
  void m1() { @A int x; @A
    int y; }
  @A void m2(@A int a, @A
    int b) { }
  @A
  AnnotationLines() { }
  @A AnnotationLines(int a) { }
  @A
  class C1 { }
  @A
  interface C2 { }
  @A
  enum C3 { @A
    X, @A Y }
  @A
  @interface C4 { @A
    int v(); }
  @A
  record C5(@A
    int x) { @A
    C5 { } }
  java.util.@A
  List b4;
  Object o = new @A
    X();
  Object p = (@A
    X) o;
  void m3() throws @A
    E { }
  List<@A
    X> b5;
  class C6 extends X implements @A
    Y { }
  @A
  <T> void m4() { }
  @A <T>
  void m5() { }
  @A static
  void m6() { }
  int b6 @A
    [];
  <@A
    T> void m7() { }
  void m8() { for (@A
    int x : y) { } try (@A
    R r = z) { } catch (@A
    E e) { } if (o instanceof @A
    X x) { } }
  @A
  @B
  @C
  int b7;
  @a.b.A
  int b8;
  @A int
  b9;
}
