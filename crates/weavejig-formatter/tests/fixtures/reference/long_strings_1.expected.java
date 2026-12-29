class T {
  String s0 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo."
          + "<ul>"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s1 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo."
          + "<ul>bar cd"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s2 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + "<ul>baryyyyyyyyyy cd"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s3 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + "<ul>baryyyyyyyyyy"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s4 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + "<ul>baryyyyyyyyyy"
          + " bar  bar  bar  bar  bar  bar  bar  bar  bar  bar ";
  String s5 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + "<ul>baryyyyyyyyyy "
          + " bar  bar  bar  bar  bar  bar  bar  bar  bar  bar ";
  String s6 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + " <ul>baryyyyyyyyyy"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s7 =
      "ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab ab foo.xxxxxxxxxx"
          + ""
          + "<ul>baryyyyyyyyyy"
          + "bar bar bar bar bar bar bar bar bar bar ";
  String s8 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s9 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv b";
  String s10 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "wwwwwwwwwwwwwwwwwwww b"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s11 =
      "xxxxxxxxxxxxxxxxxxxx "
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s12 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + " wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s13 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy y"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s14 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz\n"
          + "wwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s15 =
      "xxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyy"
          + "zzzzzzzzzzzzzzzzzzzz"
          + "\nwwwwwwwwwwwwwwwwwwww"
          + "vvvvvvvvvvvvvvvvvvvv";
  String s16 =
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
  String s17 =
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
          + "y";
  String s18 =
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
          + "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy";
  String s19 =
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
          + " y";
  String s20 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + "foo";
  String s21 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + "\n"
          + "foo";
  String s22 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n\n"
          + "foo";
  String s23 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + "\n"
          + "foo";
  String s24 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n\n"
          + "foo";
  String s25 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + "\n"
          + "\n"
          + "foo\n";
  String s26 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + "\n\n"
          + "foo\n";
  String s27 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \n"
          + " \n"
          + "foo\n";
  String s28 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \r\n"
          + "\r\n"
          + "foo\n";
  String s29 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo \t\tfoo\n";
  String s30 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo"
          + " foo foo abcd";
  String s31 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo "
          + "a"
          + "b"
          + "c"
          + "d"
          + "e"
          + "f"
          + "g";
  String s32 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo "
          + "a"
          + "b"
          + "c d"
          + "e"
          + "f"
          + "g";
  String s33 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo "
          + "a"
          + "b "
          + " c d"
          + "e"
          + "f"
          + "g";
  String s34 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo %s%n"
          + "\techo%s%n\techo%s%n\techo";
  String s35 =
      "foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo foo %s"
          + "\t%s\t%s\tfoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoo";
}
