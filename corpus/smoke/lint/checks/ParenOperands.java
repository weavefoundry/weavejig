package com.example.smoke.lint.checks;

import java.util.function.*;

public class ParenOperands {
  int f; boolean bf; String s; int[] arr; Object o;
  int m(int a, int b, boolean c, boolean d) {
    int x = 0; boolean y; String t;
    y = (a > b) == c;
    y = c == (a > b);
    y = (!c) && d;
    y = (-a) > b;
    y = (a++) > b;
    y = (++a) > (b--);
    y = (~a) > b;
    y = (c || d) || c;
    y = (c && d) && c;
    y = c && (c && d);
    y = c || (c || d);
    y = c && (d || c);
    y = (a > b) || (c && (a < b));
    y = (a > b) == (a < b);
    y = (a >= b) != (a <= b);
    y = (a == b) == (a != b);
    y = (a == b) && c;
    y = (a + b) == (a - b) && c;
    y = ((a + b) == (a - b)) && c;
    y = (a > b) & c;
    y = (a > b) | (a < b);
    y = (a > b) ^ c;
    y = (c ? d : c) && d;
    y = (y = c) && d;
    y = (bf) && (this.bf);
    y = (this.bf) && c;
    y = (isIt()) && c;
    y = (s.isEmpty()) && c;
    y = (arr[0] > 0) && c;
    y = (o instanceof String) == c;
    y = (o instanceof String str) && c;
    y = ((String) o == s) && c;
    y = (o == null) ? c : d;
    y = c ? (a > b) : (d && c);
    y = c ? (d ? c : d) : c;
    x = (m(1, 2, c, d)) + 1;
    x = (s.length()) + 1;
    x = (this.f) + 1;
    x = (arr[0]) + 1;
    x = (f) + (ParenOperands.this.f);
    x = (a++) + (--b);
    x = (-a) + (+b) - (~a);
    x = -(-a);
    x = (c ? a : b) + 1;
    x = ((int) a) + 1;
    x = (int) (a) + 1;
    x = (new ParenOperands().f) + 1;
    x = (x = a) + 1;
    x = (a) * (b);
    t = (s) + "x";
    t = (s + "x") + "y";
    t = "y" + (s + "x");
    t = "" + (a + b);
    t = "" + (c && d);
    t = "" + (a > b);
    if ((a > b) && (c)) {}
    if (!(a > b) && !(c)) {}
    if ((a > b)) {} else if ((c == d)) {}
    while ((a > b) || d) {}
    for (; (c) && (a > b); ) {}
    return (a > b) ? (a) : (b);
  }
  boolean isIt() { return ((f > 0)); }
  boolean r2(int a, int b) { return (a > b) && bf; }
  boolean r3(int a, int b) { return (a > b) == bf; }
  Object r4(Object q) { return (String) (q); }
  Object r5(int a) { return (a) > 0 ? ("x") : (null); }
  Supplier<Boolean> l1 = () -> (f > 0);
  Supplier<Boolean> l2 = () -> (f > 0) && bf;
  Function<Integer, Boolean> l3 = (q) -> (q > 0) || bf;
  Function<Integer, Boolean> l4 = ((q) -> q > 0);
  Object c1 = (Object) (() -> 1);
  int sw(int a) { return switch (a) { case 1 -> (a); case 2 -> (a + 1); default -> { yield (a); } }; }
  void calls(int a) { calls((a) + 1); calls((a + 1)); calls((a > 0) ? 1 : 2); this.calls(((a))); new ParenOperands().calls((int) (a)); }
  int[] dims = new int[(3)]; int[][] d2 = new int[(1 + 2)][(f)];
  Object lit = ('c'); Object lit2 = (1.5f); Object lit3 = (0x1L); Object lit4 = (ParenOperands.class); Object lit5 = (this); Object lit6 = (int[].class);
  Object txt = ("""
      x""");
}
