class A {
  int x =
      (2 * 8) // Object header
          + (2 * 8)
          + (2 * 8) // ObjectToPack fields
          + (8 + 8) // PackedObjectInfo fields
          + 8 // ObjectIdOwnerMap fields
          + 40;
  int x =
      (2 * 8)
          + (2 * 8)
          + (2 * 8) // ObjectToPack fields
          + (8 + 8);
  int x =
      (2 * 8) + (2 * 8) + (2 * 8) + // ObjectToPack fields
          (8 + 8);
  int x =
      a
          + b
          + c // ObjectToPack fields
          + d;
  int x =
      a + b + c + // ObjectToPack fields
          d;
  int x = a /* a */ + b + c /* ObjectToPack fields */ + d /* a */ + e;
  int x = a /* a */ + b /* a */ + c + d + e;
  int x = a + /* a */ b + c + d + e;
  int x =
      aaaaa /* a */
          + bbbbbb /* a */
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii;
  int x =
      aaaaa /* a */
          + bbbbbb /* a */
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii /* a */;
  int x =
      aaaaa
          + bbbbbb
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii /* a */;
  int x =
      aaaaa
          + bbbbbb
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh /* a */
          + iiiiiiiii
          + jjjjjj;
  int x =
      aaaaa
          + bbbbbb
          + ccccccc
          + ddddddd /* dddddddddddddddddddddddddd */
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      aaaaa + b /**/ + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii
          + jjjjjj;
  int x =
      aaaaa + /**/ b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii
          + jjjjjj;
  int x =
      aaaaa + /*aaaaaaaaaaaaa*/ b + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh
          + iiiiiiiii + jjjjjj;
  int x =
      aaaaa /* a */ * b
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj;
  int x =
      f(b /* a */)
          + ccccccc
          + ddddddd
          + eeeeeee
          + ffffffff
          + ggggggg
          + hhhhhhhh
          + iiiiiiiii
          + jjjjjj
          + kkkkkkk;
  int x = /* a */
      aaaa + ccccccc + ddddddd + eeeeeee + ffffffff + ggggggg + hhhhhhhh + iiiiiiiii + jjjjjj
          + kkkkkkk;

  void f() {
    f(
        a, b, c, // x
        d);
    f(
        a, b, c // x
        , d);
    f(
        a, b /* a */, c, d, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee,
        eeeeeeee, eeeeeeee, eeeeeeee);
    f(
        a, b, /* a */ c, d, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee,
        eeeeeeee, eeeeeeee, eeeeeeee);
    f(
        a, b /* a */, /* a */ c, d, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee,
        eeeeeeee, eeeeeeee, eeeeeeee, eeeeeeee);
    f(
        a + b, // x
        c);
    f(
        a + b, "aaaaaaaaaaaaaaaaaa" + c + d // x
        );
    f(a - 1); // x
    x = f(a - 1); // x
    x[0] = f(a - 1); // x
    x[0] = b.f(a - 1); // x
    f(a, b, c); // x
    x = aaaaaa + bbbbb; // x
  }
}
