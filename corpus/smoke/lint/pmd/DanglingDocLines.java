package com.example.smoke.lint.pmd;

/// doc for the class
class DanglingDocLines {
  /// doc for a
  int a;
  /// one
  /// two
  int b;
  ///////////
  // title
  ///////////
  int c;
  void f() {
    /// in method
    int x;
    ///////
  }
  /// before
  /** real */
  int d;
  /** real */
  /// after
  int e;
  /// one

  /// two after blank
  int g;
  int h; /// trailing
  int i;
  /// before an annotation
  @Deprecated
  int j;
  @Deprecated
  /// after an annotation
  int k;
  /// a
  // plain
  int l;
  /// b
  /* block */
  int m;
  //// four
  int n;
  ///
  int o;
  /// last in class
}
/// at the end of the file

class DanglingDocComments {
  /** one */
  /* block */
  int a;
  /** two */
  // line
  int b;
  /** three */

  int c;
  /** four */
  /** five */
  int d;
  /** six */
  /* block */
  // line
  int e;
  /** seven */
  //
  int f;
  /** eight */
  /*
   * multi
   */
  void g() {}
  /** nine */
  /* b */ void h() {}
  /** ten */ /* b */
  void i() {}
  /** eleven */
  @Deprecated /* b */ void j() {}
  /** twelve */
  /* b1 */
  /* b2 */
  class K {}
  /** thirteen */
  ///triple
  int l;
  /** fourteen */
  /***/
  int m;
  /** fifteen */
  /**/
  int n;
}
