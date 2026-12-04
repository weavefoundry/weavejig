package com.example.smoke.lint.checks;

public class Escapes {
  String a = "\u00e9";
  String b = "caf\u00e9 au lait";
  String c = "\u00e9"; // e acute
  String d = "\u00e9" /* e acute */;
  String f = "\ufeff";
  String g = "\u200b";
  String h = "\\u00e9";
  String i = "\\\u00e9";
  char j = '\u00e9';
  char k = '\u0000';
  char l = '\uFFFF';
  String m = "plain e";
  String n = "\u00e9\u00e8";
  String p = "\u0020";
  String q = "\uuu00e9";
  String r = """
      text \u00e9
      """;
  String s = "\u00e9" +
      "\u00e8"; // only second has comment
  String t = "\u00A0\u2028\u2029\u0085\u00ad\u061c\u180e\u2060";
  String u = "\u0009\u001f\u007f\u009f";
  // comment with \u00e9
  String v = "\t\n\r";
  String w = "\u00e9"; /* block after semicolon */
  String x = "\u00e9";
      // comment on next line
  String y = "a" + '\u00e9' + "\u00e8" + "z"; // tail
  String aa = "\u0041";
  String ab = "\u00e9\u00e8 "; String ac = "\u00e9"; // two on a line
  String ad = "\\\\\u00e9" + "x\\\\u00e9";
  String af = "\u00e9\n";
}
