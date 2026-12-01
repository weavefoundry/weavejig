package com.example.smoke.lint.javadoc;

/** Top. */
public class Asterisks {
  /**
     No asterisks at all.
     Second line.
   */
  int a;

  /**
   * Mixed.
     missing here
   * present here

     missing after blank
   */
  int b;

  /**
   * Misaligned asterisks.
  * one left
    * one right
   *
	 * tab indented
   */
  int c;

  /** Single line. */
  int d;

  /** Starts on first line.
   * continues.
   */
  int e;

  /**
   * Ends on last line. */
  int f;

  /**
   * Proper.
   **/
  int g;

  /**
   * Proper.
    */
  int h;

  /**
   * Proper.
  */
  int i;

  /**

   * Empty line without asterisk above.
   */
  int j;

  /**
   *
   * Leading empty asterisk line.
   */
  int k;

  /** */
  int l;

  /**
   */
  int m;

  /**
   *
   */
  int n;

  /**
   * <pre>
   code without asterisk
   * </pre>
   */
  int o;

  /**
   ** Double asterisk.
   *No space after.
   *	Tab after.
   */
  int p;

    /**
   * Opening indented more than asterisks.
   */
  int q;

  /* plain block
     comment without asterisks
   */
  int r;

  /*
   * plain with asterisks
     and one without
   */
  int s;

  /* single line plain */
  int t;

  /*
   plain no asterisks
   *
   */
  int u;

  void m() {
    /*
      inside method
    */
    /**
       javadoc in wrong place
     */
    int x;
  }
}
