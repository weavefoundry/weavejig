package com.example.smoke.lint.pmd;

import java.util.ArrayList;
import java.util.*;
import javax.annotation.Nullable;

class Base3 {
  void pack() {}
  void pack2() {}
  protected void a() {}
  protected void b() {}
  protected void c() {}
  protected void d() {}
  protected void e() {}
  protected void f() {}
  protected void g(int x) {}
  protected void h() {}
  public void i() {}
}

class Mid extends Base3 {}

class A3 extends Mid {
  @Override
  void pack() {
    super.pack();
  }

  void pack2() {
    super.pack2();
  }

  @Deprecated
  protected void a() {
    super.a();
  }

  @SuppressWarnings("x")
  protected void b() {
    super.b();
  }

  @SuppressWarnings("x")
  @Override
  protected void c() {
    super.c();
  }

  @Override
  @Deprecated
  protected void d() {
    super.d();
  }

  @Nullable
  @Override
  protected void e() {
    super.e();
  }

  @java.lang.Override
  protected void f() {
    super.f();
  }

  @Override
  protected void g(@Nullable int x) {
    super.g(x);
  }

  @Override
  protected void h() {
    /* only this */
    super.h();
    // and this
  }

  @Override
  public void i() {
    super.i();
    return;
  }
}

class L extends LinkedList<String> {
  @Override
  public boolean add(String s) {
    return super.add(s);
  }
  @Override
  public Object clone() {
    return super.clone();
  }
  @Override
  protected void removeRange(int a, int b) {
    super.removeRange(a, b);
  }
}

class M extends java.util.HashMap<String, String> {
  @Override
  public String get(Object k) {
    return super.get(k);
  }
  @Override
  public void finalize() throws Throwable {
    super.finalize();
  }
}

class X extends IllegalStateException {
  @Override
  public String getMessage() {
    return super.getMessage();
  }
  @Override
  public String toString() {
    return super.toString();
  }
}
class Outer3 {
  static class In extends Base3 {
    @Override
    protected void a() {
      super.a();
    }
  }
  class In2 extends In {
    @Override
    protected void a() {
      super.a();
    }
    @Override
    public void i() {
      super.i();
    }
  }
}
