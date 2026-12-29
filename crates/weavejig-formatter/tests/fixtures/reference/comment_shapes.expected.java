class Fixture {
  class M {
    int k; /* multi
   line */
    int l = 1; /* multi
      line */
    int m; /* multi
   * line */

    /*****
     * stars
     *****/
    int n;

    /***
     * stars
     */
    int o;

    /*****
     * stars
     * more
     *****/
    int p;

    void f() {
      /* multi
      line */
      foo(); /* multi
             line */
      int x; /* multi
        line
      line */
      int y = 1; /* multi
      line */
      return; /* multi
              line */
    } /* multi
      line */

    void g() {
      if (a) foo(); /* multi
      line */
      foo(a, /* multi
      line */ b);
      foo(a, b); /* multi
        line */
      foo(a).b(); /* multi
        line */
      x = 1; /* multi
        line */
      x++; /* multi
           line */
      throw x; /* multi
               line */
      break; /* multi
             line */
      foo(); // a
      foo(); /* multi

             line */
    }
  }

  class N {
    /*****
     * stars
     *
     * more
     * x y
     * more *****/
    int n;

    /***
     * a   b
     */
    int o;

    void f() {
      /****
       * x
       */
      a();
      /*** a
       * b */
      a();
      /*** a   b ***/
      a();
    }
  }

  class T {
    /** a */
    int a;

    /** b */
    int b;

    /** c d */
    int c;

    void f() {}
    /** d */

    void g() {
      /** e */
      foo();
      /** f */
      bar();
      /** g */
    }
    /** h */

    int d;

    /** i */
    int e; /* j */

    /** k */
    int g; // l

    int h;

    /** m */
    int i;

    int j;

    /** n */
    // o
    int k;
    /** last */
  }
}
