module m {
  requires a;
  requires transitive b;

  requires static c;
  exports d;

  opens e;


  uses f;
  provides g with h;
  exports i to j;

  requires k;
  requires l;
  // x
  requires n;
  // x

  uses o;
  /* x */

  /* y */
  uses q;

  provides r with
    s;
  provides t with u;
  opens v;
}
