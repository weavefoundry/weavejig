package com.example.smoke.lint.checkstyle;
import a.File;
import java.util.List;
import b.Unused;
import static c.St.Fld;
public class QualifiedTypeClashes<TP> {
  x.Aa a1; int b1 = Aa.foo();
  x.Ab a2; Object b2 = Ab.class;
  x.Ac a3; Object b3 = Ac::foo;
  x.Ad a4; int b4 = Ad;
  x.Ae a5; int b5 = Ae();
  x.Af a6; int b6 = q.Af;
  x.Ag a7; @Ag int b7;
  x.Ah a8; Ah.Foo b8;
  x.Ai a9; q.Ai.Foo b9;
  x.Aj c1; Object d1 = new Aj();
  x.Ak c2; Object d2 = (Ak) d1;
  x.Al c3; int Al;
  x.Am c4; void Am() {}
  x.An c5; <An> void foo(An a) {}
  x.File c6;
  a.File c7;
  x.List c8; List d8;
  x.Unused c9;
  x.Fld e1;
  x.TP e2;
  x.QualifiedTypeClashes e3;
  java.util.List e4;
  x.Ao e5; java.util.Ao.Bar f5;
  x.Ap e6; /** {@link Ap} */ int f6;
  x.Aq e7; Object f7 = new q.Aq();
  x.Ar e8; Object f8 = q.Ar.foo();
  x.As e9; Object f9 = q.As.class;
  x.At g1; List<? extends At> h1;
  x.Au g2; List<? extends q.Au> h2;
  x.Av g3; boolean h3 = a instanceof Av;
  x.Aw g4; void foo() throws Aw { }
  x.Ax g5; class Foo extends Ax { }
  x.Ay g6; void foo(Ay... a) { }
  x.Az g7; Az[] h7;
  x.Ba g8; <T extends Ba> void foo() { }
  x.Bb g9; Foo<Bb> i9;
  x.Bc i1; Object j1 = q -> { Bc c; };
  x.Bd i2; Bd<String> j2;
  X.Be i3;
  x.Y.Bf i4;
  x.y.Bg<x.y.Bh> i5;
  x.Bi i6; Object j6 = Bi.Foo.bar();
  x.Bj i7; Object j7 = foo(Bj);
  x.Bk i8; enum Ek { Bk }
  x.Bl k1; Object l1 = (Bl.Foo) x;
  x.Bm k2; Object l2 = Bm.super.foo();
  x.Bn k3; Object l3 = foo.<Bn>bar();
  x.Bo k4; Object l4 = Bo[]::new;
  x.Bp k5; Object l5 = new Bp[0];
  x.Bq k6; Object l6 = Bq[].class;
  x
    .Br k7;
  x.y
    .Bs k8;
  List<x.Bt> k9;
  Bu.Foo m1 = new x.Bu();
  x.Bv m2; class C { class Bv { } }
  _x.Bw m3; $x.Bx m4; é.By m5;
}
