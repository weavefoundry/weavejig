package com.example.smoke.lint.takeover;

class PatternVariables {
  String f;
  record R(int x, String y) {}
  void m(Object o) {
    if (o instanceof String s) {
      s = "x";
      s += "y";
      s.length();
    }
    if (o instanceof Integer i) {
      i++;
      ++i;
      i = i + 1;
      (i) = 2;
      i--;
    }
    if (o instanceof R(int x, String y)) {
      x = 1;
      y = "";
    }
    switch (o) {
      case String t -> t = "";
      case Integer n when (n = 1) > 0 -> {}
      default -> {}
    }
    String s2;
    if (o instanceof String s3) {
      s2 = s3;
      this.f = s3;
      f = s3;
    }
    if (!(o instanceof String q)) {
      return;
    }
    q = "after";
    if (o instanceof int[] a) {
      a[0] = 1;
      a = null;
    }
    if (o instanceof PatternVariables pv) {
      pv.f = "x";
      pv = null;
    }
    if (o instanceof String w) {
      Runnable r = () -> { String w2 = w; };
      String s = "shadow";
    }
  }
  void n(Object o) {
    String s = "";
    if (o instanceof Integer k) { s = "not a pattern here"; }
    if (o instanceof String s4 && (s4 = "z") != null) {}
  }
}
