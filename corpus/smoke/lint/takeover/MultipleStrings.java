package com.example.smoke.lint.takeover;

@SuppressWarnings("dup")
class MultipleStrings {
  String a = "dup";
  String b = "dup";
  String c = "three"; String d = "three"; String e = "three";
  String f = ""; String g = "";
  String h = " "; String i = " ";
  @Deprecated(since = "x") String j = "x";
  @SuppressWarnings("ann") @Deprecated(since = "ann") int k;
  String t1 = """
      text""";
  String t2 = """
      text""";
  char c1 = 'a', c2 = 'a';
  String cat = "a" + "a";
  static final String K = "konst"; String l = "konst";
  void m() { String s = "local"; switch (s) { case "local": break; } }
  String u1 = "café"; String u2 = "café";
  String p1 = "plus" + 1; String p2 = "plus" + 2;
  static { String x = "init"; String y = "init"; }
}
