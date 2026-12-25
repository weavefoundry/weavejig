module m {
  requires a;
  // x

  // y
  exports b; /*

  */
  exports c;

  // x
  opens d;
  uses f; // x

  // y

  // z
  provides g with h;
  provides g with
     i,

     k;
  // foo
  provides i with j;
}
