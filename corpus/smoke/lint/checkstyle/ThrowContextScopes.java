package com.example.smoke.lint.checkstyle;
class ThrowContextScopes {
  int field;
  void a1(int par) { new Foo() { void x() { try { } catch (E e) { throw new E(par); } } }; }
  void a2() { int loc; new Foo() { void x() { try { } catch (E e) { throw new E(loc); } } }; }
  void a3() { new Foo() { void x() { try { } catch (E e) { throw new E(field); } } }; }
  void b1(int par) { class L { void x() { try { } catch (E e) { throw new E(par); } } } }
  void b2() { int loc; class L { void x() { try { } catch (E e) { throw new E(loc); } } } }
  void b3() { class L { void x() { try { } catch (E e) { throw new E(field); } } } }
  void b4(int par) { class L { void x() { try { } catch (E e) { throw new E("a"); } } } }
  void c1(int par) { foo(() -> { try { } catch (E e) { throw new E(par); } }); }
  void c2() { int loc; foo(() -> { try { } catch (E e) { throw new E(loc); } }); }
  void c3() { foo((int lq) -> 1); try { } catch (E e) { throw new E(lq); } }
  void c4() { foo(lq -> { foo(() -> { try { } catch (E e) { throw new E(lq); } }); }); }
  void c5() { foo((int lq) -> { foo(() -> { try { } catch (E e) { throw new E(lq); } }); }); }
  void c6() { foo(lq -> { new Foo() { void x() { try { } catch (E e) { throw new E(lq); } } }; }); }
  void d1() { try { } catch (E e) { foo(() -> { try { } catch (F f) { throw new E(e); } }); } }
  void d2() { try { } catch (E e) { foo(lq -> { throw new E("a"); }); } }
  void d3() { try { } catch (E e) { throw new field("a"); } }
  void d4() { try { } catch (E e) { throw new E("a").with("b"); } }
  void d5() { try { } catch (E e) { throw new E<field>("a"); } }
  void d6() { try { } catch (E e) { throw foo.new E("a"); } }
  void d7() { try { } catch (E e) { throw e.foo(new E("a")); } }
  void d8() { try { } catch (E e) { class L { void x() { throw new E("a"); } } } }
  void d9() { try { } catch (E e) { class L { { throw new E("a"); } } } }
  void f1() { class L { int lf; } try { } catch (E e) { throw new E(lf); } }
  void f2() { class L { void x(int xp) { int xl; } } try { } catch (E e) { throw new E(xl); } }
  void f3() { class L { void x(int xp) { int xl; } } try { } catch (E e) { throw new E(xp); } }
  void f4() { new Foo() { void x(int xp) { int xl; } }; try { } catch (E e) { throw new E(xl); } }
  void f5() { new Foo() { void x(int xp) { int xl; } }; try { } catch (E e) { throw new E(xp); } }
  void f6() { try { } catch (F ff) { } try { } catch (E e) { throw new E(ff); } }
  void f7() { try { } catch (F ff) { int inff; } try { } catch (E e) { throw new E(inff); } }
  void f8() { try (r1) { } catch (E e) { throw new E(r1); } }
  Object o1 = new Foo() { int anf; { try { } catch (E e) { throw new E(anf); } } };
  Object o2 = new Foo() { { try { } catch (E e) { throw new E(field); } } };
  Object o3 = foo(lq -> { try { } catch (E e) { throw new E(lq); } });
  Object o4 = foo(lq -> { int loc; try { } catch (E e) { throw new E(loc); } });
  Object o5 = foo((lq, lr) -> { int loc; try { } catch (E e) { throw new E(lr); } });
  { int loc; foo(() -> { try { } catch (E e) { throw new E(loc); } }); }
  { foo(() -> { int loc; try { } catch (E e) { throw new E(loc); } }); }
  class In { class In2 { void x() { try { } catch (E e) { throw new E(field); } } } }
  void g1() { enum L { A; void x() { try { } catch (E e) { throw new E(field); } } } }
  void g2() { try { } finally { try { } catch (E e) { throw new E(1); } } }
  void g3() { try { } catch (E e) { if (e instanceof Foo q) { throw new E(q); } } }
  void g4() { try { } catch (E e) { switch (e) { case Foo q -> throw new E(q); } } }
  void g5() { if (x instanceof Foo(Bar comp2, var comp3)) { try { } catch (E e) { throw new E(comp3); } } }
  void g6() { for (var v1 : x) { } try { } catch (E e) { throw new E(v1); } }
  void g8() { foo(new Foo() { int nf; }); try { } catch (E e) { throw new E(nf); } }
  void g9() { try { } catch (E e) { throw new E("a" + "b".foo(field)); } }
}
