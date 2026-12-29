package com.example.smoke.lint.checkstyle;
public class SeeTags {
  /**
   * @see #b
   * @see #a
   * @see #foo()
   * @see #SeeTags()
   * @see #a
   */
  void a1() { }
  /**
   * @see Foo
   * @see #a
   * @see Foo#x
   * @see Bar
   * @see a.Foo
   * @see Bar#x
   * @see a.b
   * @see a.Bar
   * @see a.Foo#x
   * @see a.Bar
   * @see a.b
   */
  void a2() { }
  /**
   * @see #foo(int, int)
   * @see #foo(int)
   * @see #foo()
   * @see #foo
   */
  void a3() { }
  /**
   * @see #foo()
   * @see #bar()
   * @see #foo(int)
   * @see #bar(int)
   */
  void a4() { }
  /**
   * @see Foo
   * @see "Book"
   * @see <a href="x">y</a>
   * @see #foo
   */
  void a5() { }
  /**
   * @see Foo#foo()
   * @see Foo#x
   * @see Foo#Foo()
   * @see Foo#foo(int)
   * @see Foo#Foo(int)
   * @see Bar#x
   * @see Bar#foo()
   */
  void a6() { }
  /**
   * @see Foo##frag
   * @see #x
   * @see Foo label text
   * @see #y
   * @see Foo#x(int) label
   * @see Bar
   */
  void a7() { }
  /**
   * @see #foo(int)
   * @see #bar()
   * @see #foo()
   * @see #baz()
   * @see #baz(int, int)
   * @see #baz(int)
   */
  void a8() { }
  /**
   * @see Foo.Bar
   * @see Foo
   * @see a.Foo.Bar
   * @see Foo
   * @see a.b.c
   * @see a.Foo
   * @see x
   * @see Foo
   */
  void a9() { }
  /** @see Foo
   * @see #x */
  int f;
  /** @see Foo
   * @see #x */
  class C { }
  /**
   * @see a
   * @see mod/a.Foo
   * @see Foo
   */
  void b1() { }
  /**
   * @see a.Foo#x
   * @see Foo#x
   * @see Foo
   * @see a.Foo
   * @see #x
   */
  void b2() { }
  /**
   * @see Foo
   * @param x x
   * @see #x
   */
  void b3(int x) { }
  /**
   * @see #CONST
   * @see #field
   * @see #Const
   * @see #Other()
   * @see #field2
   */
  void b4(int x) { }
  /**
   * @see Foo#bar(int)
   * @see Foo#x(int)
   * @see Foo#bar()
   * @see Baz#bar(int)
   * @see Foo#bar()
   */
  void b5(int x) { }
}
