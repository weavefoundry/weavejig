package com.example.smoke.lint.checkstyle;
class ThrowContext {
  int outerField;
  static class In {
    int inField;
    void a() { try { } catch (E e) { throw new E(outerField); } }
    void b() { try { } catch (E e) { throw new E(inField); } }
    void c() { try { } catch (E e) { throw new E(later); } }
    void c2() { try { } catch (E e) { throw new E(outerLater); } }
    int later;
  }
  void d() { try { } catch (E e) { throw new E(inField); } }
  void d1(int otherParam) { int otherLocal; }
  void e() { try { } catch (E e) { throw new E(otherParam); } }
  void f() { try { } catch (E e) { throw new E(otherLocal); } }
  void g() { { int blk; } try { } catch (E e) { throw new E(blk); } }
  void h() { for (int i = 0; ; ) { } try { } catch (E e) { throw new E(i); } }
  void i() { try (A res = b) { } catch (E e) { throw new E(res); } }
  void i2() { try (A res = b; B r3 = c) { try { } catch (E e) { throw new E(r3); } } }
  void j() { if (x instanceof Foo pat) { try { } catch (E e) { throw new E(pat); } } }
  void j2() { if (x instanceof Foo(int comp)) { try { } catch (E e) { throw new E(comp); } } }
  void k() { for (int j : x) { try { } catch (E e) { throw new E(j); } } }
  void l() { for (int j = 0; ; ) { try { } catch (E e) { throw new E(j); } } }
  void m() { try { } catch (E e) { throw new E(after); } int after; }
  void m2() { int early = 1, second = 2; try { } catch (E e) { throw new E(second); } }
  void n() { Runnable r = () -> { int lam; }; try { } catch (E e) { throw new E(lam); } }
  void n2() { foo(lp -> 1); try { } catch (E e) { throw new E(lp); } }
  void o() { class Loc { int locField; } try { } catch (E e) { throw new E(locField); } }
  void o2() { int before; new Foo() { void x() { try { } catch (E e) { throw new E(before); } } }; }
  void o3() { new Foo() { int anon; void x() { try { } catch (E e) { throw new E(anon); } } }; }
  void o4() { new Foo() { int anon; void x() { } }; try { } catch (E e) { throw new E(anon); } }
  void o5() { switch (x) { case 1: int sw; default: try { } catch (E e) { throw new E(sw); } } }
  void o6() { switch (x) { case Foo cp -> { try { } catch (E e) { throw new E(cp); } } } }
  void o7() { try { } catch (E e) { throw new E(outerLater); } }
  void o8() { try { } catch (E e) { throw new E(e.outerField); } }
  void o9() { while (x) { int w1; try { } catch (E e) { throw new E(w1); } } }
  { int init; try { } catch (E e) { throw new E(init); } }
  static { int init2; try { } catch (E e) { throw new E(init2); } }
  static { try { } catch (E e) { throw new E(init2); } }
  ThrowContext(int cp1) { try { } catch (E e) { throw new E(cp1); } }
  Runnable r = () -> { try { } catch (E e) { throw new E(outerField); } };
  Runnable r2 = () -> { try { } catch (E e) { throw new E(1); } };
  int outerLater;
  int m1, multi;
  void p() { try { } catch (E e) { throw new E(multi); } }
  void q() { try { } finally { throw new E("a"); } }
  void r() { try { throw new E("a"); } catch (E e) { } }
  void s() { try { } catch (E e) { try { throw new E("a"); } catch (F f) { } } }
  void t(int this1) { try { } catch (E | F e) { throw new E("a"); } }
}
class Sub extends ThrowContext { void a() { try { } catch (E e) { throw new E(outerField); } } }
