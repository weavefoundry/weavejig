package com.example.smoke.lint.javadoc;

/**Top no space. */
public class AsterisksMore {
  /**
   * Text.
   text on last line */
  int a;

  /**
   * Text.
   *text
   *<p>tag
   *{@code x}
   *@since 1
   **bold**
   *
   */
  int b;

  /**No space single. */
  int c;

  /**
   *Text.*/
  int d;

  /*

   empty line above and text without star
   */
  int e;

  /*
   * all good
   */
  int f;

  /* one
   * two */
  int g;

  /* one
     two */
  int h;

  /*
   * text
   last line text */
  int i;

  /*
   * text
*/
  int j;

  /***
   * Three stars opener.
   */
  int k;

  /*****
   stars no asterisk line
   *****/
  int l;

  // line comment
  int m;

  /**
   * Javadoc then code. */ int n;

  /**
    * Asterisk at level 2 everywhere.
    */
  int o;

	/**
	 * Tab indented javadoc.
	 */
  int p;

  /**
   * Text.
   * <pre>
   *   code
   * </pre>
     */
  int q;
}
