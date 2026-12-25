class PrematureDeclarations { int f; boolean b; int[] arr;
  int a() { int x = 0; if (b) return 1; return x; }
  int a2() { final int x = 0; if (b) return 1; return x; }
  int a3() { int x; if (b) return 1; x = 1; return x; }
  int a4() { int x = 0; if (b) throw new RuntimeException(); return x; }
  int a5() { int x = 0; if (b) return x; return x; }
  int a6() { int x = 0; if (b) { x = 1; return 1; } return x; }
  int a7() { int x = 0; if (b) x = 1; if (b) return 1; return x; }
  int a8() { int x = 0; x = 1; if (b) return 1; return x; }
  int a9() { int x = 0; if (b) return 1; x = 1; return x; }
  int a10() { int x = 0; if (b) return 1; return 2; }
  int a11() { int x = 0, y = 1; if (b) return y; return x; }
  int a12() { int x = 0; int y = 1; if (b) return y; return x; }
  int a13() { int x = 0; q(); if (b) return 1; return x; }
  int a14() { int x = 0; q(); q(); return x; }
  int a15() { int x = 0; while (b) { if (b) break; if (b) return 1; } return x; }
  int a16() { int x = 0; while (b) { if (b) break; if (b) continue; } return x; }
  int a17() { while (b) { int x = 0; if (b) break; q(x); } return 1; }
  int a18() { while (b) { int x = 0; if (b) continue; q(x); } return 1; }
  int a19() { int x = 0; Runnable r = () -> { return; }; return x; }
  int a20() { int x = 0; Object r = new Object() { int z() { return 1; } }; return x; }
  int a21() { int x = 0; try { if (b) return 1; } finally { q(); } return x; }
  int a22() { int x = 0; try { q(); } catch (Exception e) { return 1; } return x; }
  int a23() { int x = 0; try { throw new Exception(); } catch (Exception e) { } return x; }
  int a24() { int x = 0; { if (b) return 1; } return x; }
  int a25() { int x = 0; synchronized (this) { if (b) return 1; } return x; }
  int a26() { int x = 0; switch (f) { case 1: return 1; default: } return x; }
  int a27() { int x = 0; assert b; return x; }
  int a28() { int x = 0; if (b) return 1; else q(x); return 1; }
  int a29() { int x = 0; if (x == 1) return 1; return x; }
  int a30() { int x = 0; if (b) { if (b) return 1; q(x); } return x; }
  int a31() { int x = 0; for (int i = 0; i < x; i++) return 1; return x; }
  int a32() { int x = f; f = 1; if (b) return 1; return x; }
  int a33() { int x = f; int y = 0; if (b) return 1; return x + y; }
  int a34(int p) { int x = p; p = 2; if (b) return 1; return x; }
  int a35(int p) { int x = p; if (b) return 1; p = 2; return x; }
  int a36(int p) { int x = p; if (p++ > 1) return 1; return x; }
  int a37() { int x = arr[0]; arr[0] = 1; if (b) return 1; return x; }
  int a38() { int x = f; q(); if (b) return 1; return x; }
  int a39() { int x = f; if (b) { q(); return 1; } return x; }
  int a40() { int x = f; if (g()) return 1; return x; }
  int a41() { int x = 1; if (g()) return 1; return x; }
  int a42() { int x = 1; if (b) return 1; Runnable r = () -> q(x); return 1; }
  int a43() { int x = 1; Runnable r = () -> q(x); if (b) return 1; return x; }
  int a44() { int x; if (b) { x = 1; } else { return 1; } return x; }
  int a45() { int x; if (b) return 1; return 2; }
  int a46() { int x = 0; switch (f) { case 1 -> { return 1; } default -> { } } return x; }
  int a47() { int x = 0; if (b) return 1; x++; return x; }
  int a48() { int x = 0; if (b) return 1; x++; return 1; }
  int a49() { int x = 0; if (b) return 1; x += 1; return 1; }
  int a50() { int x = 0; if (b) return 1; q(x = 1); return 1; }
  int a51() { switch (f) { case 1: int x = 0; if (b) return 1; q(x); } return 1; }
  int a52() { int x = 0; do { if (b) return 1; } while (b); return x; }
  int a53() { int x = 0; for (int i : arr) { if (b) return 1; } return x; }
  int a54() { int x = 0; for (;;) { if (b) return x; if (b) return 1; } }
  int a55() { int x = 0; try { if (b) return 1; q(x); } finally { } return x; }
  int a56() { int x = 0; class L { int l() { return 1; } } return x; }
  int a57() { int x = 0; l: { if (b) return 1; } return x; }
  int a58() { int[] x = {1}; if (b) return 1; x[0] = 1; return 1; }
  int a59() { int x = 0; int y = x; if (b) return 1; return y; }
  int a60() { for (int x = 0; ; ) { if (b) return 1; q(x); } }
  int a61() { try (java.io.Reader r = null) { if (b) return 1; q(r); } catch (Exception e) { if (b) return 1; q(e); } return 1; }
  int a62(int p) { if (b) return 1; return p; }
  PrematureDeclarations() { int x = 0; if (b) return; q(x); }
  { int x = 0; if (b) throw new RuntimeException(); q(x); }
  Runnable r = () -> { int x = 0; if (b) return; q(x); };
  int a63() { Runnable r = () -> { int x = 0; if (b) return; q(x); }; return 1; }
  int a64() { int x = 0; if (b) { throw new RuntimeException(); } else { return x; } }
  int a65() { int x = this.f; this.f = 2; if (b) return 1; return x; }
  int a66() { String x = getS(); setS("a"); if (b) return 1; q(x); return 1; }
  int a67() { boolean x = b; if (x = true) return 1; q(x); return 1; }
  int a68() { int x = 0; int z = switch (f) { case 1 -> { yield 1; } default -> throw new RuntimeException(); }; return x; }
  int a69() { int x = 0; if (b) System.exit(1); return x; }
  int a70() { int x = 0; if (b) { return 1; } if (b) { return 2; } return x; }
  int a71() { int x = f; int y = f = 2; if (b) return 1; return x; }
  String getS() { return ""; } void setS(String s) { } boolean g() { return b; } void q(Object... o) { }
}
