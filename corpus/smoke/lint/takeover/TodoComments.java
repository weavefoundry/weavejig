package com.example.smoke.lint.takeover;

class TodoComments {
  //buffer.append("x");
  // spaced
  /*block*/
  /* spaced block */
  /**javadoc*/
  /** spaced doc */
  /*
   * multi
   *nospace
   */
  /*
  word at line start
   */
  //
  ///triple
  //	tab
  int a; //trailing
  int b; /*x*/ int c;
  /**
   *nospace
   * @param x
   *@return y
   */
  int d;
  /*a
b*/
  int e;
}
