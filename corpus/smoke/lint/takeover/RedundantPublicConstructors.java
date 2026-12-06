package com.example.smoke.lint.takeover;

class RedundantPublicConstructors {
  public RedundantPublicConstructors() {}
  protected class A {
    public A() {}
    public class AA { public AA() {} }
    class AB { public AB() {} }
  }
  public class B {
    public B() {}
    protected class BA { public BA() {} }
  }
  private class C {
    public C() {}
    public class CA { public CA() {} }
    protected class CB { public CB() {} }
  }
  class D {
    public D() {}
    protected static class DA { public DA() {} }
  }
  interface I {
    class IA { public IA() {} }
    interface II { class IIA { public IIA() {} } }
  }
  void m() {
    class L { public L() {} }
  }
  enum E { X; public class EA { public EA() {} } }
  protected record R(int a) { public R(int a, int b) { this(a); } public class RA { public RA() {} } }
}
