package com.example.smoke.lint.checks;

public class Tokens {
  String a = "tab\u0009x";
  String c = "oct\011 \012 \015 \042 \047 \134";
  char d = '\011';
  char e = '\u0041';
  String f = "fine\t\n";
  String g = """
      block \011 \u0009
      """;
  int h = 0x1F; long i = 10l; long j = 0XABL; float k = 1.5f; double l = 2.5D; double m = 0x1.8p1;
  // comment with \011 and TODO
  /* block TODO */
  int todoIdent;
}
