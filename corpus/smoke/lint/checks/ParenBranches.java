package com.example.smoke.lint.checks;

public class ParenBranches {
  int f; String s; int[] arr; Object o; ParenBranches next;
  void m(int a, boolean c) {
    int x; boolean y;
    y = (s.isEmpty()) ? c : c;
    y = c ? (s.isEmpty()) : c;
    y = c ? c : (this.c());
    y = c ? (this.f > 0) : c;
    y = c ? c : (a > 0);
    y = c ? (!c) : (c && c);
    y = (this.c) ? c : c;
    x = c ? (-a) : (a++);
    x = c ? ((int) a) : (arr[0]);
    x = (c ? a : a) > 0 ? (next.f) : (ParenBranches.this.f);
    x = ((String) o).length() + ((int) a);
    y = ((String) o) == s;
    y = !((Boolean) o);
    x = -((int) a);
    x = (int) ((long) a);
    x = arr[(this.f)];
    x = (this.arr)[(arr[0])];
    m((this.f), (s.isEmpty()));
    x = (this.f) << 2;
    x = 1 + -(this.f);
    y = (this.c)
        && c;
  }
  boolean c() { return true; } boolean c;
}
