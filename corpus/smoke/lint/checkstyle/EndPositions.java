package com.example.smoke.lint.checkstyle;
/** x */
class EndPositions {
  /** a
   * b */
  int a;
  /**
   * b */
  int b;
  /** a
   */
  int c;
  /** a
   **/
  int d;
  /**
   * a **/
  int e;
  /**
   * a
   * */
  int f;
  /**
   a
  */
  int g;
  /* a
     b */
  int h;
  void m() {
    /** a
      b */
    int x;
  }
  /** a
    b */
  /** a
    b */
  int i;
  /** a
    b */
  { }
  /**
   * <b x */
  int j;
  /** a
   * b */
  // x
  int k;
  /**
   * b */ int l;
  /**
   */ int m;
  /**

    */
  int n;
  /***
   ****/
  int o;
  /**
   * {@code x */
  int q;
  @A /** x
    y */ int r;
  int s; /** x
  y */
  /** x
  y */
}
/** x
  y */
