class A {
  int x =
      a /* a */ + b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii
          + jjjjjj;
  int x =
      a /* aa */
          + b
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      a /* aa */ + b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii
          + jjjjjj;
  int x =
      a /**/ + b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii + jjjjjj;
  int x =
      a /**/ + b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii + jjjjjj;
  int x =
      a + b // x
          + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii + jjjjjj;
  int x =
      a
          + bb //  xxx
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      a
          + bb //  xxx
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      a
          + bbb // xxxx
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      a + bbbbbb // x
          + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii + jjjjjj;
  int x =
      a
          + bbb /* a */
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      a + b /* a */ + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii
          + jjjjjj;

  void f() {
    f(
        a, b // x
        , ccccccc, ddddddd, eeeeeee, ffffffff, ggggggg, hhhhhhhh, iiiiiiiii, jjjjjj);
    f(
        a,
        b /* aaaaaaaaaa */,
        ccccccc,
        ddddddd,
        eeeeeee,
        ffffffff,
        ggggggg,
        hhhhhhhh,
        iiiiiiiii,
        jjjjjj);
    f(
        a, b, /* aaaaaaaaaa */ ccccccc, ddddddd, eeeeeee, ffffffff, ggggggg, hhhhhhhh, iiiiiiiii,
        jjjjjj);
    f(
        a, b, /* aaaaaaaaaa */ ccccccc, ddddddd, eeeeeee, ffffffff, ggggggg, hhhhhhhh, iiiiiiiii,
        jjjjjj);
    f(
        a, b, // aaaaaaaaaaaaaa
        ccccccc, ddddddd, eeeeeee, ffffffff, ggggggg, hhhhhhhh, iiiiiiiii, jjjjjj);
    f(
        a,
        b,
        ccccccc,
        ddddddd,
        eeeeeee,
        ffffffff,
        ggggggg,
        hhhhhhhh,
        iiiiiiiii,
        jjjjjj /* aaaaaaaaaaaaaaaa */);
    f(a, b, ccccccc, ddddddd, eeeeeee, ffffffff, ggggggg, hhhhhhhh, iiiiiiiii, jjjjjj /* a */);
  }
}
