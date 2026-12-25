package a;
interface X1 { Object clone(); void finalize(); Class<?> getClass2(); String toString(); }
interface X2 { default String x() { return ""; } }
interface X3 extends X2 { default String x() { return "a"; } Object clone(); }
class X4 implements X3 { public String x() { return X3.super.x(); } public Object clone() { return this; } }
class X5 { private int a; public Object clone() throws CloneNotSupportedException { return super.clone(); } void wait2() { } public boolean equals(Object... o) { return true; } }
@interface X6 { String toString2(); int hashCode(); }
class X7 { <T> void c(T t) { } void d(Object t) { } <T extends Number> void e(T t) { } void f(Number n) { } }
class X8 extends X7 { void c(Object t) { } void d(Object t) { } void e(Number t) { } }
class X9 { X7 z = new X7() { void d(Object o) { } void q() { Runnable r = new Runnable() { public void run() { } }; } }; void q() { class Loc implements Runnable { public void run() { } } } }
abstract class Y1 implements Runnable { public abstract void run(); }
abstract class Y2 { public abstract String toString(); protected abstract void finalize(); }
class Y3 { @Deprecated
  public String toString() { return ""; }
  /** doc */
  public int hashCode() { return 1; }
  // x
  public native boolean equals(Object o);
}
