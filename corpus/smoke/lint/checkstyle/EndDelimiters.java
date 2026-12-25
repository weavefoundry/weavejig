package com.example.smoke.lint.checkstyle;
/** x **/
class EndDelimiters {
  /** x ***/
  int a;
  /** x **/ int b;
  /**
   * x
   **/
  int c;
  /***/
  int d;
  /****/
  int e;
  /** **/
  int f;
  /** * */
  int g;
  /** x* */
  int h;
  /** x * */
  int i;
  /** x**/
  int j;
  void m() { /** x **/ int k; /** y **/ }
  /* x **/
  int l;
  /** <b x **/
  int n;
  /** {@code x **/
  int o;
  /** @return **/
  int p;
  /** @return x **/
  int q;
  /** {@code x} **/
  int r;
  /*** x **/
  int s;
  /**
   * x
   ****/
  int t;
  /** x **/
  /** x **/
  int u;
  /** x **/
  { }
  /*****/
  int v;
  /******/
  int w;
  /** **
   **/
  int y;
}
