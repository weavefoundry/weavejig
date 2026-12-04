package com.example.smoke.lint.checks;

public class FieldNames {
  int foo;
  int fooBar;
  int f;
  int fA;
  int fa;
  int mValue;
  int Foo;
  int FOO;
  int fooBAR;
  int fooBAr;
  int fooB;
  int fooBa;
  int foo1;
  int foo12Bar;
  int foo_bar;
  int foo_Bar;
  int foo_1;
  int foo1_2;
  int foo1_2_3;
  int foo1_b;
  int foo_;
  int _foo;
  int foo__bar;
  int guava33_4_5;
  int gradle_9_5_1;
  int parseXml;
  int parseXML;
  int parseXMLDoc;
  int aB;
  int ab;
  int a1;
  int a_1;
  int x1y;
  int xY;
  int test;
  int testFoo;
  int test_foo;
  int testFoo_barBaz;
  int testFoo_BarBaz;
  int testFoo_b;
  int testFoo_bar_baz;
  int test_1;
  int test1_2;
  int testA_b;
  int foo$bar;
  int $foo;
  int fooÄ;
  int äfoo;
  int fooBar2Baz;
  int foo2B;
  int foo2bar;
  int getURL;
  int getUrl;
  int isX;
  int iPhone;
  int eBay;
  int toString_;
  int a_b;
  int ab_cd;
  int ab_c;
  int ab_1c;
  int ab1_2c;
  int ab1_c2;
  int jdk17_0_1;
  int testLogin_failsGracefully12;
  int login_fails;
  int fooB1;
  int fB1;
  int f1;
  int f1a;
  int f_1;
  int fooBar_;
  int foo_2Bar;
  static int Static_Bad;
  static final int Static_Final_Bad = 1;
  final int Final_Bad = 1;
  private final String Priv_Bad = null;
  interface I { int Iface_Bad = 1; }
  @interface An { int Anno_Bad = 1; }
  enum E { Const_Bad; int Enum_Field_Bad; }
  record R(int Comp_Bad) { static int Rec_Static_Bad; }
  void m() { int Local_Bad; Object o = new Object() { int Anon_Bad; }; class L { int Local_Class_Bad; } }
}
