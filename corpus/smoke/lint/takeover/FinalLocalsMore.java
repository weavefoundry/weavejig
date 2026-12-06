package com.example.smoke.lint.takeover;

class FinalLocalsMore {
  int field;
  void m(int p1) {
    try { field = 1; } catch (RuntimeException c1) { field = 2; }
    try { field = 1; } catch (RuntimeException c2) { p1 = 2; }
    try { field = 1; } catch (RuntimeException c3) { int x = 2; }
    try { field = 1; } catch (RuntimeException c4) { m(1); }
    try { field = 1; } catch (RuntimeException c5) { }
    int tr;
    try { tr = 1; } catch (RuntimeException c6) { tr = 2; }
    try { field = 1; } catch (RuntimeException | Error c7) { }
    try { field = 1; } catch (final RuntimeException c8) { }
    try { field = 1; } catch (RuntimeException c9) { c9 = null; }
  }
  void n(int p1) {
    int thr1;
    if (p1 > 0) { thr1 = 1; throw new RuntimeException(); }
    thr1 = 2;
    int thr2;
    if (p1 > 0) { thr2 = 1; } else { throw new RuntimeException(); }
    int thr3;
    if (p1 > 0) { thr3 = 1; throw new RuntimeException(); } else { thr3 = 2; }
    thr3 = 3;
    int ret1;
    if (p1 > 0) { ret1 = 1; return; }
    ret1 = 2;
    while (p1 > 0) {
      int br1;
      if (p1 > 1) { br1 = 1; break; }
      br1 = 2;
      int co1;
      if (p1 > 1) { co1 = 1; continue; }
      co1 = 2;
    }
    int thr4;
    if (p1 > 0) { thr4 = 1; if (p1 > 2) { throw new RuntimeException(); } }
    thr4 = 2;
    int thr5;
    if (p1 > 0) { throw new RuntimeException(); }
    thr5 = 2;
    int thr6;
    if (p1 > 0) { thr6 = 1; System.out.println(); throw new RuntimeException(); }
    thr6 = 2;
    int thr7;
    switch (p1) { case 1: thr7 = 1; throw new RuntimeException(); default: break; }
    thr7 = 2;
    int thr8;
    try { thr8 = 1; throw new RuntimeException(); } catch (RuntimeException e) { }
    thr8 = 2;
    int thr9;
    { thr9 = 1; }
    thr9 = 2;
    int thr10;
    if (p1 > 0) thr10 = 1;
    else thr10 = 2;
    int thr11;
    if (p1 > 0) { thr11 = 1; } else if (p1 > 1) { thr11 = 2; } else { thr11 = 3; }
    int thr12;
    if (p1 > 0) { thr12 = 1; } else if (p1 > 1) { thr12 = 2; }
    int thr13;
    if (p1 > 0) { thr13 = 1; throw new RuntimeException(); }
    else if (p1 > 1) { thr13 = 2; }
    int t1;
    int u1 = p1 > 0 ? (t1 = 1) : 2;
    int t2;
    boolean u2 = p1 > 0 && (t2 = 1) > 0;
    int sw1;
    switch (p1) { case 1: sw1 = 1; case 2: sw1 = 2; }
    int sw2;
    switch (p1) { case 1: sw2 = 1; sw2 = 2; break; default: }
    int sw3;
    switch (p1) { case 1: sw3 = 1; break; default: }
    sw3 = 5;
    int lam;
    Runnable r = () -> { int q; q = 1; };
    int an;
    Object o = new Object() { void f() { int q2; q2 = 1; } };
    int lp;
    for (int i = 0; i < 2; i++) { lp = i; }
    int lp2;
    do { lp2 = 1; } while (p1 > 3);
    int lp3;
    for (;;) { lp3 = 1; break; }
  }
}
