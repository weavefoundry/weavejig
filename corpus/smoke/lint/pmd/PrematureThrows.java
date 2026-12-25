class PrematureThrows { int f; boolean b; String s;
  int a1() { int x = f; if (b) throw new RuntimeException(); return x; }
  int a2() { int x = f; if (b) throw new RuntimeException("" + g()); return x; }
  int a3() { int x = f; if (b) throw make(); return x; }
  Object a4() { int x = f; if (b) return new Object(); return x; }
  int a5() { int x = f; if (b) return g(); return x; }
  int a6() { int x = f; if (b) { return g(); } return x; }
  int a7() { int x = f; if (b) { g(); return 1; } return x; }
  int a8() { int x = f; if (b) { RuntimeException e = new RuntimeException(); throw e; } return x; }
  int a9() { int x = f; if (b) throw new RuntimeException().unk(); return x; }
  int a10() { int x = f; if (b) throw (RuntimeException) new RuntimeException(); return x; }
  int a11() { int x = f; if (b) throw new RuntimeException(new Object().toString()); return x; }
  int a12() { int x = f; if (b) throw new RuntimeException(s.trim() + f); return x; }
  int a13() { int x = f; if (b) throw new RuntimeException(String.format("%s", f)); return x; }
  int a14() { int x = f; if (b) return f = 2; return x; }
  int a15() { int x = f; if (b) throw new RuntimeException(new Exception()); return x; }
  int a16() { int x = f; if (s.equals("")) throw new RuntimeException(); return x; }
  int a17() { int x = f; for (int i = 0; i < 3; i++) { if (b) return 1; } return x; }
  int a18() { int x = f; for (int i = 0; i < 3; i++) { if (b) throw new RuntimeException(); } return x; }
  int a19() { int x = f; int y; y = 1; if (b) return 1; return x + y; }
  int a20() { int y; int x = f; y = 1; if (b) return 1; return x + y; }
  int a21() { int x = f; int[] y = {1}; y[0] = 1; if (b) return 1; return x; }
  int a22() { int x = f; if (g() == 1) throw new RuntimeException(); return x; }
  int a23() { int x = f; for (String t : s.split("a")) { if (b) return 1; } return x; }
  int a24() { int x = f; String t = s.trim(); if (t.isEmpty()) return 1; return x; }
  int a25() { int x = f; try { if (b) return 1; } finally { g(); } return x; }
  int a26() { int x = f; if (b) return 1; g(); return x; }
  int a27() { int x = f; if (b) { return 1; } else { g(); } return x; }
  int g() { return 1; } RuntimeException make() { return null; }
}
