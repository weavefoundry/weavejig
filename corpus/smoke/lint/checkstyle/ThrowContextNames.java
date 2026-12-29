package com.example.smoke.lint.checkstyle;
class ThrowContextNames extends Base {
  int field; static final int CONST = 1; static final String S = "a";
  void m0(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(foo.field, e);
    }
  }
  void m1(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(Foo.field, e);
    }
  }
  void m2(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(other.field, e);
    }
  }
  void m3(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(other.param, e);
    }
  }
  void m4(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(field(), e);
    }
  }
  void m5(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(other.field(), e);
    }
  }
  void m6(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new field(), e);
    }
  }
  void m7(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E((field) null, e);
    }
  }
  void m8(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(e.field, e);
    }
  }
  void m9(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(super.field, e);
    }
  }
  void m10(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(this.param, e);
    }
  }
  void m11(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(field.x, e);
    }
  }
  void m12(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(field.x(), e);
    }
  }
  void m13(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(ThrowContextNames.this.field, e);
    }
  }
  void m14(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(ThrowContextNames.CONST, e);
    }
  }
  void m15(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(foo.new In(), e);
    }
  }
  void m16(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new int[] { param }, e);
    }
  }
  void m17(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new int[param], e);
    }
  }
  void m18(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new Foo() { int y = param; }, e);
    }
  }
  void m19(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new Foo() { int y = 1; }, e);
    }
  }
  void m20(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new Foo() { int y() { return field; } }, e);
    }
  }
  void m21(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new Foo() { int y() { int field = 1; return field; } }, e);
    }
  }
  void m22(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(() -> { return field; }, e);
    }
  }
  void m23(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(() -> { int q; }, e);
    }
  }
  void m24(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(param -> param, e);
    }
  }
  void m25(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(param -> 1, e);
    }
  }
  void m26(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(switch (param) { default -> 1; }, e);
    }
  }
  void m27(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(switch (1) { default -> 1; }, e);
    }
  }
  void m28(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(e == null ? 1 : field, e);
    }
  }
  void m29(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(e instanceof Foo field, e);
    }
  }
  void m30(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(e instanceof Foo q && q.x(), e);
    }
  }
  void m31(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      int field = 1; throw new E(field, e);
    }
  }
  void m32(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      int param2 = param; throw new E(param2, e);
    }
  }
  void m33(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      for (int i : more) { throw new E(i, e); }
    }
  }
  void m34(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      for (int i = 0; ; ) { throw new E(i, e); }
    }
  }
  void m35(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      int q = 1; { throw new E(q, e); }
    }
  }
  void m36(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      E e2 = e; throw new E(e2, param);
    }
  }
  void m37(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      try { int z; } catch (F f) { throw new E(e, f); }
    }
  }
  void m38(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      try { int z; } catch (F f) { throw new E(inCatch, f); }
    }
  }
  void m39(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      try { int z; } catch (F f) { throw new E(z, f); }
    }
  }
  void m40(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      try { int z; } catch (F f) { } throw new E(z, e);
    }
  }
  void m41(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { int lf; void x() { throw new E(lf); } }
    }
  }
  void m42(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { int lf; void x(int pp) { throw new E(pp); } }
    }
  }
  void m43(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { int lf; void x() { throw new E(param); } }
    }
  }
  void m44(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { void x() { try { } catch (F f) { throw new E(param); } } }
    }
  }
  void m45(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { void x() { try { } catch (F f) { throw new E(inCatch); } } }
    }
  }
  void m46(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { int lf; void x() { try { } catch (F f) { throw new E(lf); } } }
    }
  }
  void m47(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      class L { int lf; } throw new E(lf);
    }
  }
  void m48(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Runnable r = () -> { try { } catch (F f) { throw new E("a"); } };
    }
  }
  void m49(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Runnable r = () -> { try { } catch (F f) { throw new E(inCatch); } };
    }
  }
  void m50(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Runnable r = () -> { int w = 1; try { } catch (F f) { throw new E(w); } };
    }
  }
  void m51(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Function r = w -> { try { } catch (F f) { throw new E(w); } };
    }
  }
  void m52(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Function r = (w, v) -> { try { } catch (F f) { throw new E(v); } };
    }
  }
  void m53(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      Function r = (int w) -> { try { } catch (F f) { throw new E(w); } };
    }
  }
  void m54(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      switch (x) { case 1: throw new E("a"); }
    }
  }
  void m55(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      switch (x) { case 1 -> throw new E("a"); default -> { throw new E(param); } }
    }
  }
  void m56(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      int s = switch (x) { case 1 -> throw new E("a"); default -> { throw new E(param); } };
    }
  }
  void m57(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      synchronized (x) { throw new E("a"); }
    }
  }
  void m58(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      label: throw new E("a");
    }
  }
  void m59(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(E.CODE, "a");
    }
  }
  void m60(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(lateField);
    }
  }
  void m61(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E("a" + "b" + 1);
    }
  }
  void m62(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(param).foo("x");
    }
  }
  void m63(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(foo::field);
    }
  }
  void m64(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new E(new ThrowContextNames(param) { });
    }
  }
  void m65(int param, String... more) throws E {
    int local = 1; Foo foo; final int fin = 1;
    try { int inTry = 1; }
    catch (E e) { int inCatch = 2;
      throw new Outer.E("x");
    }
  }
  int lateField;
}
