package com.example.smoke.lint.checks;

public class ParenPrimaries {
  int f; String s; int[] arr; Object o; ParenPrimaries next;
  void m(int a, boolean c) {
    int x;
    x = (s.trim()).length();
    x = (this.s).length();
    x = (next.next).f;
    x = (arr)[0];
    x = (next.arr)[0];
    x = (arr[0]) + (this).f;
    x = ((ParenPrimaries) o).f;
    x = ((String) o).length();
    x = (new ParenPrimaries()).f;
    x = (new int[1])[0];
    x = (c ? s : s).length();
    x = (s + s).length();
    x = (ParenPrimaries.class).hashCode();
    x = (ParenPrimaries.this).f;
    x = (super.toString()).length();
    x = -(s.length());
    x = -(this.f);
    boolean y = !(s.isEmpty());
    y = !(this.c());
    y = (s.isEmpty()) ? c : c;
    y = c ? (s.isEmpty()) : (this.c());
    y = (s.isEmpty()) instanceof Object;
    y = (this.o) instanceof String;
    y = ((String) o) instanceof Object;
    y = (!c) == c;
    y = (-a) == a;
    y = (a++) != a;
    x = (-a) * 2;
    x = (a++) % 2;
    x = (~a) & 1;
    x = (-a) << 1;
    y = (c && c) & c;
    y = (c || c) | c;
    x = (int) (s.length());
    x = (int) (this.f);
    Object q = (Object) (arr[0]);
  }
  boolean c() { return true; }
}
