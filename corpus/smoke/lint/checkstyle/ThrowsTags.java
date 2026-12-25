package com.example.smoke.lint.checkstyle;
public class ThrowsTags {
  /**
   * @throws B b
   * @throws A a
   * @exception C c
   * @throws B b
   */
  void a1() { }
  /**
   * @throws b.A b
   * @throws a.B a
   * @throws a.C a
   * @throws B a
   */
  void a2() { }
  /**
   * @throws a b
   * @throws B a
   * @throws A a
   * @throws a a
   */
  void a3() { }
  /**
   * @throws B
   * @throws A
   */
  void a4() { }
  /**
   * @throws C x
   * @param b
   * @throws B x
   * @throws A x
   */
  void a5(int b) { }
  /**
   * @throws C x
   * @throws A x
   * @throws B x
   * @throws A x
   */
  void a6() { }
  /** @throws C x
   * @throws A x */
  int f1;
  /** @throws C x
   * @throws A x */
  class X1 { }
  /**
   * @throws MyError x
   * @throws java.lang.OutOfMemoryError x
   * @exception ErrorX x
   * @throws Error x
   * @throws MyerRor x
   * @throws Myerror x
   */
  void b1() { }
  /**
   * @throws MyError x
   * @throws java.lang.OutOfMemoryError x
   * @throws a.OtherError x
   * @throws NewError x
   */
  void b2() { throw new MyError(); if (x) { throw new OutOfMemoryError(); } throw new b.OtherError(); foo(new NewError()); }
  /**
   * @throws MyError x
   * @throws AError x
   * @throws BError x
   * @throws CError x
   */
  ThrowsTags() { foo(() -> { throw new MyError(); }); new Object() { void m() { throw new AError(); } }; throw (new BError()); throw new CError() { }; }
  /** @throws MyError x */
  int f2;
  /** @throws MyError x */
  interface X2 {
    /** @throws MyError x */
    void m() throws MyError;
  }
  /** @throws MyError x */ void b3() { MyError e = new MyError(); throw e; }
  /** @throws Outer.MyError x */ void b4() { throw new Outer.MyError(); }
  /** @throws Outer.MyError x */ void b5() { throw new MyError(); }
  /** @throws MyError */ void b6() { }
  /** @throws MyError#foo x
    * @throws MyError. x */ void b7() { }
}
