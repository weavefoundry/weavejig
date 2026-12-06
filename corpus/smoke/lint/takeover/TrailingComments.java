package com.example.smoke.lint.takeover; // after package

import java.util.List; /* after import */

class TrailingComments { // after brace
  int a; // trailing
  int b; /* trailing block */
  // own line
  /* own line block */
  int c; /* mid */ int d;
  void m() {
    if (a > 0) {
    } // after close
    foo(); /* multi
      line */
    /* start */ int e;
    int f; // NOPMD
    int g; //
    foo(a,
        b); // closing
    foo(a,
        b
    ); // format chars
    foo(); } // two closers
  void foo(int... x) {
  } /* block after close */
  /** javadoc */ int h;
  int i; /** trailing javadoc */
  /* a */ /* b */
  int j; /* a */ /* b */
  int k; /* multi
   line */ int l;
  int n; /* multi
   line trailing */
  ; // semi
  }; // class end
