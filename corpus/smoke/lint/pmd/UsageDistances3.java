class UsageDistances3 { int fl;
 void a0(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = 3; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b0(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = 3; if (p > 1) return 1; foo(x); return 2; }
 void a1(int p) { int q = 0; int r = 0; int[] ar = null; var x = (q = 3); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b1(int p) { int q = 0; int r = 0; int[] ar = null; var x = (q = 3); if (p > 1) return 1; foo(x); return 2; }
 void a2(int p) { int q = 0; int r = 0; int[] ar = null; var x = 1 + (q = 3); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b2(int p) { int q = 0; int r = 0; int[] ar = null; var x = 1 + (q = 3); if (p > 1) return 1; foo(x); return 2; }
 void a3(int p) { int q = 0; int r = 0; int[] ar = null; var x = q++; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b3(int p) { int q = 0; int r = 0; int[] ar = null; var x = q++; if (p > 1) return 1; foo(x); return 2; }
 void a4(int p) { int q = 0; int r = 0; int[] ar = null; var x = ++q; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b4(int p) { int q = 0; int r = 0; int[] ar = null; var x = ++q; if (p > 1) return 1; foo(x); return 2; }
 void a5(int p) { int q = 0; int r = 0; int[] ar = null; var x = -(q--); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b5(int p) { int q = 0; int r = 0; int[] ar = null; var x = -(q--); if (p > 1) return 1; foo(x); return 2; }
 void a6(int p) { int q = 0; int r = 0; int[] ar = null; var x = q += 2; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b6(int p) { int q = 0; int r = 0; int[] ar = null; var x = q += 2; if (p > 1) return 1; foo(x); return 2; }
 void a7(int p) { int q = 0; int r = 0; int[] ar = null; var x = new int[] { q = 3 }; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b7(int p) { int q = 0; int r = 0; int[] ar = null; var x = new int[] { q = 3 }; if (p > 1) return 1; foo(x); return 2; }
 void a8(int p) { int q = 0; int r = 0; int[] ar = null; var x = p == 1 ? q = 3 : 4; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b8(int p) { int q = 0; int r = 0; int[] ar = null; var x = p == 1 ? q = 3 : 4; if (p > 1) return 1; foo(x); return 2; }
 void a9(int p) { int q = 0; int r = 0; int[] ar = null; var x = ar[0] = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b9(int p) { int q = 0; int r = 0; int[] ar = null; var x = ar[0] = 1; if (p > 1) return 1; foo(x); return 2; }
 void a10(int p) { int q = 0; int r = 0; int[] ar = null; var x = ar[0]++; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b10(int p) { int q = 0; int r = 0; int[] ar = null; var x = ar[0]++; if (p > 1) return 1; foo(x); return 2; }
 void a11(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = fl++; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b11(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = fl++; if (p > 1) return 1; foo(x); return 2; }
 void a12(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = bar(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b12(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = bar(); if (p > 1) return 1; foo(x); return 2; }
 void a13(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = p++; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b13(int p) { int q = 0; int r = 0; int[] ar = null; var x = q = p++; if (p > 1) return 1; foo(x); return 2; }
 void a14(int p) { int q = 0; int r = 0; int[] ar = null; var x = r = q = 3; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b14(int p) { int q = 0; int r = 0; int[] ar = null; var x = r = q = 3; if (p > 1) return 1; foo(x); return 2; }
 void a15(int p) { int q = 0; int r = 0; int[] ar = null; var x = this.fl = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 int b15(int p) { int q = 0; int r = 0; int[] ar = null; var x = this.fl = 1; if (p > 1) return 1; foo(x); return 2; }
}
