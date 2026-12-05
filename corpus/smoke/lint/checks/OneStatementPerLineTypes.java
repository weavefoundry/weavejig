class OneStatementPerLineTypes {
  interface K { public static interface L { public void m(); } }
  interface K2 { interface L2 { void m(); } }
  interface K3 { void a(); interface L3 { void m(); } }
  class C { class D { int f; } }
  interface K4 { interface L4 { } }
  interface K5 { int X = 1; interface L5 { void m(); } }
}
