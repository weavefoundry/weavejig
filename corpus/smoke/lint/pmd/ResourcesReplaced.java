import java.io.*;
import java.util.*;
import java.util.stream.*;
class ResourcesReplaced { InputStream fld; ResourcesReplaced oth; boolean flag; int z;
  void h1() { InputStream in = open(); if (flag) x(); try { } finally { in.close(); } }
  void h2() { InputStream in = open(); if (flag) { x(); } try { } finally { in.close(); } }
  void h3() { InputStream in = open(); if (flag) { z = 1; } else { return; } try { } finally { in.close(); } }
  void h4() { InputStream in = open(); for (int i = 0; ; ) x(); try { } finally { in.close(); } }
  void h5() { InputStream in = open(); for (int i = 0; ; ) return; try { } finally { in.close(); } }
  void h6() { InputStream in = open(); while (flag) z = 1; try { } finally { in.close(); } }
  void h7() { InputStream in = open(); while (flag) x(); try { } finally { in.close(); } }
  void h8() { InputStream in = open(); do { z = 1; } while (flag); try { } finally { in.close(); } }
  void h9() { InputStream in = open(); switch (z) { case 1: z = 1; } try { } finally { in.close(); } }
  void h10() { InputStream in = open(); for (int i : arr) z = 1; try { } finally { in.close(); } }
  void h11() { InputStream in = open(); for (int i : arr) x(); try { } finally { in.close(); } }
  void h12() { InputStream in = open(); z += 1; try { } finally { in.close(); } }
  void h13() { InputStream in = open(); if (flag) { if (flag) return; } try { } finally { in.close(); } }
  void h14() { InputStream in = open(); if (flag) { while (flag) break; } try { } finally { in.close(); } }
  void h15() { InputStream in = open(); if (flag) z++; try { } finally { in.close(); } }
  void h16() { InputStream in = open(); l: z = 1; try { } finally { in.close(); } }
  void h17() { InputStream in = open(); --z; try { } finally { in.close(); } }
  void h18() { InputStream in = open(); if (flag) ; try { } finally { in.close(); } }
  void h19() { InputStream in = open(); if (flag) { } try { } finally { in.close(); } }
  void h20() { InputStream in = open(); if (flag) { int q = 1; } try { } finally { in.close(); } }
  void h21() { InputStream in = open(); if (flag) new A(); try { } finally { in.close(); } }
  void h22() { InputStream in = open(); if (flag) { try { x(); } catch (E e) { } } try { } finally { in.close(); } }
  void h23() { InputStream in = open(); if (flag) { synchronized (this) { } } try { } finally { in.close(); } }
  void h24() { InputStream in = null; if (flag) return; try { in = open(); } finally { in.close(); } }
  void h25() { InputStream in = open(); int z = 1; try { } finally { in.close(); } x(); }
  void h26() { InputStream in = open(); x(); try (in) { } }
  void h27() { InputStream in = open(); try { } finally { } x(); try { } finally { in.close(); } }
  void h28() { InputStream in = open(); int q; q = 1; in.foo = 1; try { } finally { in.close(); } }
  void h29() { InputStream in = open(); x(); try { x(); try { } finally { in.close(); } } finally { } }
  void h30() { InputStream in = open(); try { x(); } finally { in.close(); } try { } finally { in.close(); } }
  void h31() { InputStream in = open(); x(); try { } finally { z = 1; } try { } finally { in.close(); } }
  void i1() { InputStream in = open(); in = open(); try { } finally { in.close(); } }
  void i2() { InputStream in = open(); try { in = open(); } finally { in.close(); } }
  void i3() { InputStream in = null; try { in = open(); in = open(); } finally { in.close(); } }
  void i4() { InputStream in = null; try { in = open(); in.close(); in = open(); } finally { in.close(); } }
  void i5() { InputStream in = null; try { in = open(); in = new A(in); } finally { in.close(); } }
  void i6() { InputStream in = open(); try { if (x()) in = open(); } finally { in.close(); } }
  void i7() { InputStream in = open(); try { if (x()) { in.close(); in = open(); } } finally { in.close(); } }
  void i8() { InputStream in = open(); try { in = null; } finally { in.close(); } }
  void i9() { InputStream in = open(); try { in = wrap(in); } finally { in.close(); } }
  void i10() { InputStream in = open(); try { in = new A(); } finally { in.close(); } }
  void i11() { InputStream in = open(); try { in = fld; } finally { in.close(); } }
  void i12() { InputStream in = open(); try { InputStream o = in; in = open(); } finally { in.close(); } }
  void i13() { InputStream in; try { in = open(); in = open(); } finally { in.close(); } }
  void i14() { InputStream in = null; try { if (x()) in = open(); else in = open(); } finally { in.close(); } }
  void i15() { InputStream in = null; try { if (in == null) in = open(); } finally { in.close(); } }
  void i16() { InputStream in = open(); try { if (in == null) in = open(); } finally { in.close(); } }
  InputStream i17() { InputStream in = open(); in = open(); return in; }
  InputStream i18() { InputStream in = null; in = open(); in = open(); return in; }
  void i19() { InputStream in = open(); in = open(); }
  void i20() { InputStream in = open(); try { while (x()) in = open(); } finally { in.close(); } }
  void i21() { InputStream in = null; while (x()) { try { in = open(); } finally { in.close(); } } }
  void i22() { InputStream in = null; try { in = open(); } finally { in.close(); } try { in = open(); } finally { in.close(); } }
  void i23() { InputStream in = open(); in.close(); in = open(); try { } finally { in.close(); } }
  void i24() { InputStream in = open(); try { x(); } finally { in.close(); in = null; } }
  void i25() { InputStream in = open(); try { x(); in = open(); in = open(); } finally { in.close(); } }
  void i26() { InputStream in = open(); try { IOUtils.closeQuietly(in); in = open(); } finally { in.close(); } }
  void i27() { InputStream in = open(); try { close(in); in = open(); } finally { in.close(); } }
  void i28(InputStream p) { InputStream in = p; try { in = open(); } finally { in.close(); } }
  void i29() { InputStream in = new ByteArrayInputStream(null); try { in = open(); } finally { in.close(); } }
  void i30() { InputStream in = open(); try { in = (InputStream) open(); in = x() ? in : null; } finally { in.close(); } }
  void i31() { InputStream in = open(); try { x(); } catch (E e) { in = open(); } finally { in.close(); } }
  void j1() { try (InputStream a = open()) { InputStream b = new A(a); } }
  void j2() { try (InputStream a = open()) { InputStream b = a.sub(); } }
  void j3() { try (InputStream a = open()) { InputStream b = new A(a); try { } finally { b.close(); } } }
  void j4() { try (InputStream a = open()) { InputStream b; b = new A(a); } }
  InputStream j5() { try (InputStream a = open()) { InputStream b = wrap(a); return b; } }
  void j6() { try (InputStream a = open()) { try { InputStream b = wrap(a); } finally { } } }
  void j7() { try (InputStream a = open()) { InputStream b = use2(1, a); } }
  void j8() { try (Foo a = foo()) { InputStream b = a.in(); InputStream c = wrap(a.in()); InputStream d = use(a); } }
  void j9() { try (InputStream a = open()) { InputStream b = new A(new B(a)); InputStream c = (InputStream) a; InputStream d = x() ? a : null; } }
  void j10() { try (InputStream a = open()) { StringWriter b = new StringWriter(a); } }
  boolean x() { return true; } InputStream open() { return null; } InputStream wrap(InputStream i) { return i; } int use2(Object o) { } int[] arr; void close(Object o) { } void f(Object p) { }
}
class A extends InputStream { } class B extends InputStream { } class E extends Exception { }
