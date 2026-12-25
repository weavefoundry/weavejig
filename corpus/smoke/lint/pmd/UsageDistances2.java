class UsageDistances2 { int fl;
 void m1(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m2(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m3(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m4(int p) { int x = 1; int d1 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m5(int p) { int x = 1; int d1 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m6(int p) { int x = 1; int d1 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m7(int p) { int x = 1; int d1 = 1; int d2 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m8(int p) { int x = 1; int d1 = 1; int d2 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m9(int p) { int x = 1; int d1 = 1; int d2 = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m10(int p) { int x = 1; foo(); foo(); foo(); foo(); int d1 = 1; foo(); foo(); foo(x); }
 void m11(int p) { int x = 1; foo(); foo(); foo(); foo(); int d1 = 1; foo(); foo(); foo(); foo(x); }
 void m12(int p) { int x = 1; foo(); foo(); foo(); foo(); int d1 = 1; foo(); foo(); foo(); foo(); foo(x); }
 void m13(int p) { int x = 1; foo(); foo(); foo(); foo(); int d1 = 1; int d2 = 1; foo(); foo(); foo(x); }
 void m14(int p) { int x = 1; foo(); foo(); foo(); foo(); int d1 = 1; int d2 = 1; foo(); foo(); foo(); foo(x); }
 void m15(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); int d1 = 1; foo(x); }
 void m16(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); int d1 = 1; foo(x); }
 void m17(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); int d1 = 1; int d2 = 1; foo(x); }
 void m18(int p) { int x = 1; foo(); int d1 = 1; int d2 = 1; int d3 = 1; int d4 = 1; int d5 = 1; int d6 = 1; int d7 = 1; foo(x); }
 void m19(int p) { int x = 1; foo(); int d1 = 1; int d2 = 1; int d3 = 1; int d4 = 1; int d5 = 1; int d6 = 1; foo(x); }
 void m20(int p) { int x = 1; foo(); foo(); int d1 = 1; int d2 = 1; int d3 = 1; int d4 = 1; int d5 = 1; int d6 = 1; int d7 = 1; foo(x); }
 void m21(int p) { int x = 1; foo(); foo(); int d1 = 1; int d2 = 1; int d3 = 1; int d4 = 1; int d5 = 1; int d6 = 1; foo(x); }
 void m22(int p) { int x = 1; int d1 = p(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m23(int p) { int x = 1; int d1 = p(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m24(int p) { int x = 1; int d1 = p(); int d2 = p(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m25(int p) { int x = 1; int d1, e1; foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m26(int p) { int x = 1; int d1, e1; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m27(int p) { int x = 1; ; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m28(int p) { int x = 1; ; foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m29(int p) { int x = 1; class L0 { } foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m30(int p) { int x = 1; class L0 { } foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m31(int p) { int x = 1; int d1 = 1; class L12 { } foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m32(int p) { int x = 1; int d1 = 1; class L12 { } foo(); foo(); foo(); foo(); foo(); foo(); foo(x); }
 void m33(int p) { int x = 1; foo(); foo(); foo(); int d1 = 1; foo(); foo(); foo(); int d2 = 1; foo(); foo(); foo(); foo(); foo(x); }
 void m34(int p) { int x = 1; int d1 = 1; int d2 = 1; int d3 = 1; int d4 = 1; foo(); int d5 = 1; int d6 = 1; int d7 = 1; int d8 = 1; foo(x); }
 void m35(int p) { int x = 1; foo(); foo(); foo(); foo(); foo(); foo(); class L42 { } int d1 = 1; foo(x); }
 void m36(int p) { var x = fl = 3; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m37(int p) { var x = (fl = 3); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m38(int p) { var x = 1 + (fl = 3); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m39(int p) { var x = fl++; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m40(int p) { var x = -fl; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m41(int p) { var x = fl += 2; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m42(int p) { var x = ++fl; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m43(int p) { var x = p = 3; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m44(int p) { var x = new int[] { p = 3 }; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m45(int p) { var x = (int) (p = 3); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
 void m46(int p) { var x = p == 1 ? p = 3 : 4; foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo(); foo();  foo(x); }
}
