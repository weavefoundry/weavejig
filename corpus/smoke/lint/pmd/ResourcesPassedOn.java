import java.io.*;
import java.util.*;
import java.util.stream.*;
class ResourcesPassedOn { InputStream fld; ResourcesPassedOn oth; boolean flag;
  void d1() { InputStream in = open(); try { } finally { if (null != in) in.close(); } }
  void d2() { InputStream in = open(); try { } finally { if (in != null && x()) in.close(); } }
  void d3() { InputStream in = open(); try { } finally { if (flag) in.close(); } }
  void d4() { InputStream in = open(); try { } finally { if (in == null) { } else in.close(); } }
  void d5() { InputStream in = open(); try { } finally { if (x()) { if (in != null) in.close(); } } }
  void d6() { InputStream in = open(); try { } finally { if (in != null) { if (x()) in.close(); } } }
  void d7() { InputStream in = open(); try { } finally { if (x()) { } in.close(); } }
  void d8() { InputStream in = open(); try { } finally { if (in != null && in.x()) in.close(); } }
  void d9() { InputStream in = open(); try { } finally { if (oth != null) in.close(); } }
  void d10() { InputStream in = open(); try { } finally { if (in instanceof A) in.close(); } }
  void d11() { InputStream in = open(); try { } finally { if (x()) close(in); } }
  void d12() { InputStream in = open(); try { } finally { while (x()) in.close(); } }
  void d13() { InputStream in = open(); try { } finally { switch (1) { case 1: in.close(); } } }
  void d14() { InputStream in = open(); try { } finally { try { x(); } catch (Exception e) { in.close(); } } }
  void d15() { InputStream in = open(); try { } finally { boolean q = x() && in.close(); } }
  void d16() { InputStream in = open(); try { } finally { if (Objects.nonNull(in)) in.close(); } }
  void d17() { InputStream in = open(); try { } finally { if (in != null || flag) in.close(); } }
  void d18() { InputStream in = open(); try { } finally { if (oth.a != null) in.close(); } }
  void e1() { InputStream in = open(); int z = 1; z++; try { } finally { in.close(); } }
  void e2() { InputStream in = open(); fld = null; try { } finally { in.close(); } }
  void e3() { InputStream in = open(); fld = open(); try { } finally { in.close(); } }
  void e4() { InputStream in = open(); x(); try { } finally { in.close(); } }
  void e5() { InputStream in = open(); int z = use2(in); try { } finally { in.close(); } }
  void e6() { InputStream in = open(); new A(); try { } finally { in.close(); } }
  void e7() { InputStream in = open(); if (flag) z = 1; try { } finally { in.close(); } }
  void e8() { InputStream in = open(); if (x()) z = 1; try { } finally { in.close(); } }
  void e9() { InputStream in = open(); if (flag) return; try { } finally { in.close(); } }
  void e10() { InputStream in = open(); if (flag) throw new E(); try { } finally { in.close(); } }
  void e11() { InputStream in = open(); try { x(); } catch (E e) { } try { } finally { in.close(); } }
  void e12() { InputStream in = open(); ; try { } finally { in.close(); } }
  void e13() { InputStream in = open(); { x(); } try { } finally { in.close(); } }
  void e14() { InputStream in = null; x(); try { in = open(); } finally { in.close(); } }
  void e15() { InputStream in; x(); try { in = open(); } finally { in.close(); } }
  void e16() { InputStream in = null; in = open(); x(); try { } finally { in.close(); } }
  void e17() { InputStream in = null; in = open(); try { } finally { in.close(); } }
  void e18() { InputStream in = open(); synchronized (this) { x(); } try { } finally { in.close(); } }
  void e19() { InputStream in = open(); for (int i = 0; i < 2; i++) z++; try { } finally { in.close(); } }
  void e20() { InputStream in = open(); assert flag; try { } finally { in.close(); } }
  void e21() { InputStream in = open(); Runnable r = () -> x(); try { } finally { in.close(); } }
  void e22() { InputStream in = open(); class L { void m() { x(); } } try { } finally { in.close(); } }
  void e23() { InputStream in = open(); if (x()) { try { } finally { in.close(); } } else { x(); } }
  void e24() { InputStream in = open(); { x(); try { } finally { in.close(); } } }
  void e25() { InputStream in = open(); if (flag) { x(); try { } finally { in.close(); } } }
  void e26() { InputStream in = open(); try { x(); } finally { x(); in.close(); } }
  void e27() { InputStream in = open(); x(); synchronized (this) { try { } finally { in.close(); } } }
  void e28() { InputStream in = open(); try { try { } finally { x(); } } finally { in.close(); } }
  void e29() { InputStream in = open(); while (x()) { x(); try { } finally { in.close(); } } }
  void e30() { { InputStream in = open(); } }
  void f1(InputStream p) { InputStream in = wrap(p); }
  void f2(InputStream p) { InputStream in = new A(new B(p)); }
  void f3(InputStream p) { InputStream in = p.sub(); }
  void f4(InputStream p) { InputStream in = (InputStream) p; }
  void f5(InputStream p) { InputStream in; in = p; }
  void f6(InputStream p) { InputStream in; in = new A(p); }
  void f7(InputStream p) { InputStream in = null; if (x()) in = p; else in = open(); }
  void f8(InputStream p) { InputStream in = x() ? p : open(); }
  void f9(InputStream p) { InputStream in = new A(1, p); }
  void f10(InputStream p) { InputStream in = p == null ? open() : p; }
  void f11(InputStream p) { InputStream in = Objects.requireNonNull(p); }
  void f12(InputStream p) { InputStream in = this.wrap(p); }
  void f13(String p) { InputStream in = wrap(p); }
  void f14(String p) { InputStream in = new FileInputStream(p); }
  void f15(Object p) { InputStream in = (InputStream) p; }
  void f16(ResourcesPassedOn p) { InputStream in = p.open(); }
  void f17(ResourcesPassedOn p) { InputStream in = p.fld; }
  void f18() { InputStream in = open(); InputStream b = new A(in); }
  void f19() { InputStream in = open(); try (InputStream b = in) { InputStream c = b; InputStream d = new A(b); } }
  void f20(InputStream... p) { InputStream in = p[0]; }
  void f21(List<InputStream> p) { InputStream in = p.get(0); for (InputStream i : p) { } }
  void f22(InputStream p) { Runnable r = () -> { InputStream in = p; }; }
  void f23() { f((InputStream p) -> { InputStream in = p; }); }
  void f24() { f(p -> { InputStream in = p; InputStream in2 = open(); }); }
  void f25(InputStream p) { InputStream in = new A(p.x()); }
  void f26(InputStream p) { InputStream in = new A(p) { }; }
  void f27() { try { } catch (E p) { InputStream in = p; } }
  void f28(InputStream p) { new Object() { void m() { InputStream in = p; InputStream i2 = open(); } }; }
  void g1() { InputStream a = open(); InputStream b = new A(a); try { } finally { b.close(); } }
  void g2() { InputStream a = open(); InputStream b = wrap(a); try { } finally { b.close(); } }
  void g3() { InputStream a = open(); InputStream b = a; try { } finally { b.close(); } }
  void g4() { InputStream a = null; InputStream b = null; try { a = open(); b = new A(a); } finally { b.close(); } }
  void g5() { InputStream a = open(); try { InputStream b = new A(a); } finally { a.close(); } }
  void g6() { InputStream a = open(); try { InputStream b = wrap(a); } finally { a.close(); } }
  void g7() { InputStream a = open(); try { InputStream b = a; } finally { a.close(); } }
  boolean x() { return true; } InputStream open() { return null; } InputStream wrap(InputStream i) { return i; } int use2(Object o) { } int z; void close(Object o) { } void f(Object p) { }
}
class A extends InputStream { } class B extends InputStream { } class E extends Exception { }
