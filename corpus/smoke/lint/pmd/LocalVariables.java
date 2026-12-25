package a;
import java.util.*;
class LocalVariables extends Base {
  LocalVariables() { super(); int a; a = 1; }
  LocalVariables(int q) { int a; super(); int b; }
  LocalVariables(long q) { this(); int a; int b = 1; }
  LocalVariables(char q) { a(); super(); int a; }
  LocalVariables(short q) { int a = 1; this(); int b; }
  LocalVariables(byte q) { int z; }
  void m1() { int b; int a; String c; int d = 1; int e; var v = 1; int f; foo(); int g; int h = 2; }
  void m2() { int a = 1; int b; int c = 2; }
  void m3() { foo(); int a; { int b; foo(); int c; } int d; }
  void m4() { for (int i = 0; ; ) { int a; } for (int x : y) { foo(); int b; } }
  void m5() { try (Reader r = null) { int a; foo(); int b; } catch (E e) { int c = 1; } finally { int d; int e2; } }
  void m6(int k) { switch (k) { case 1: int a; foo(); int b; case 2: int c; break; case 3: foo(); int d; default: int e = 1; int f; } }
  void m7(int k) { switch (k) { case 1 -> { int a; foo(); int b; } default -> { int c = 1; int d; } } }
  void m8() { Runnable r = () -> { int a; foo(); int b; }; int c; }
  void m9() { final int a; @Deprecated int b; final int c = 1; int d; }
  void m10() { int a, b; int c = 1, d; int e, f = 2; int g; }
  void m11() { ; int a; }
  void m12() { class L { int z; void q() { int w; } } int a; }
  void m13() { if (a) { int b; int a; } else { int d = 1; } int c; while (b) { int q; } }
  void m14() { lab: { int a; foo(); int b; } int c; }
  void m15() { var x = 1; int a; var y = 2; int b = 3; int c; }
  void m16() { int a[]; int[] b; String[] c; List<String> d; }
  void m17() { synchronized (this) { int a; foo(); int c; } assert a; int d; }
  static { int a; foo(); int b; }
  { int a = 1; }
  int f = switch (1) { case 1: int a; foo(); int b; yield 1; default: yield 2; };
  int g = switch (1) { case 1 -> { int a = 1; int b; yield 1; } default -> 2; };
  void m18() { return; }
  void m19() { int b1; int B2; int a1; int A2; String s; Integer t; }
}
