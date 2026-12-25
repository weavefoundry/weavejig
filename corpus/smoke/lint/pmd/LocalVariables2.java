package a;
import java.util.*;
class LocalVariables2 extends Base {
  void m0() { foo(); var x = 1; }
  void m1() { foo(); int b; int a; }
  void m2() { int c; int a; int b; }
  void m3() { int c, a; int b; }
  void m4() { int a, z; int b, c; int x, d; }
  void m5() { int b; var a = 1; int a2; }
  void m6() { int a = 1; int b; }
  void m7() { final String b; int c; @X String a; }
  void m8() { int a; for (;;) { } int c; int b; }
  void m9() { java.lang.String a; Integer b; }
  void m10() { List<String> a; List<Integer> b; List c; int[] d; int e; long[][] f; byte g[]; }
  void m11() { int c; int a; { int e; int d; } }
  LocalVariables2() { int b; super(); int a; }
  LocalVariables2(int i) { super(); int b; int a; }
  LocalVariables2(long i) { foo(); super(); int b; int a; }
  LocalVariables2(char i) { int b; int a; super(); int d; int c; }
  void m12(int k) { switch (k) { case 1: int b; int a; default: int d; int c; } }
  void m13() { int a; assert a; }
  void m14() { int B; int a; int A; int b; int _z; int $y; }
  void m15() { class Q { Q() { } } record R() { } interface I { } int a; }
  void m16() { int a; class Q { } int b; }
  void m17() { if (a) { } else foo(); int a; yield1(); }
  record RR(int x) { RR { int b; this.y(); int a; } }
  void m18() { return; }
  void m19() { int x1; int x10; int x2; int xA; int x_; int xa; int xB; int Ab; int aB; int ab; }
}
