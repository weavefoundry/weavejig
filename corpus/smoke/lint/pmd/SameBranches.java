package a;
class SameBranches {
  int a(int x, boolean b) {
    if (b) { return 1; } else { return 1; }
    if (b) return 1; else return 1;
    if (b) { return 1; } else return 1;
    if (b) return 1; else { return 1; }
    if (b) { return 1; } else { return (1); }
    if (b) { x = 1; } else { x = 1; }
    if (b) { x = 1; } else { x  =  1 ; /* c */ }
    if (b) { x = 1; } else if (x > 1) { x = 1; }
    if (b) { x = 1; } else if (x > 1) { x = 1; } else { x = 1; }
    if (b) { x = 1; } else if (x > 1) { x = 2; } else { x = 1; }
    if (b) { x = 1; }
    if (b) { } else { }
    if (b) ; else ;
    if (b) ; else { }
    if (b) { ; } else { }
    if (b) { { x = 1; } } else { x = 1; }
    if (b) { int q = 1; } else { int q = 1; }
    if (b) { int q = 1; } else { int r = 1; }
    if (b) { class A { } } else { class A { } }
    if (b) { Runnable r = () -> { }; } else { Runnable r = () -> { }; }
    if (b) { x++; x--; } else { x++; x--; }
    if (b) { a(1, true); } else { a(01, true); }
    if (b) { a("a" + 'c', null); } else { a("a" + 'c', null); }
    if (b) { this.a(1, b); } else { a(1, b); }
    if (b) { final int q = 1; } else { int q = 1; }
    if (b) { for (;;) { x = 1; } } else { for (;;) { x = 1; } }
    x = b ? 1 : 1;
    x = b ? 1 : (1);
    x = b ? (1) : (1);
    x = b ? x + 1 : x + 1;
    x = b ? x : x;
    x = b ? 1 : 2;
    x = b ? a(1, b) : a(1, b);
    x = b ? b ? 1 : 1 : 2;
    x = b ? 'a' : 'a';
    x = b ? 0x1 : 1;
    x = b ? 1L : 1l;
    switch (x) { case 1: x = 1; break; case 2: x = 1; break; }
    while (b) { if (b) { continue; } else { continue; } }
    return b
       ? 1 : 1;
  }
}
