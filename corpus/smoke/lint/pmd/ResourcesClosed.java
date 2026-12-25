import java.io.*;
import java.util.*;
class ResourcesClosed { InputStream fld; ResourcesClosed oth;
  void b1() { InputStream in = open(); try { } finally { close(in); } }
  void b2() { InputStream in = open(); try { } finally { closeQuietly(in); } }
  void b3() { InputStream in = open(); try { } finally { IOUtils.closeQuietly(in); } }
  void b4() { InputStream in = open(); try { } finally { IOUtils.close(in); } }
  void b5() { InputStream in = open(); try { } finally { cleanup(in); } }
  void b6() { InputStream in = open(); try { } finally { cleanupNo(in); } }
  void b7() { InputStream in = open(); try { } finally { other(1, in); } }
  void b8() { InputStream in = open(); try { } finally { try { in.close(); } catch (IOException e) { } } }
  void b9() { InputStream in = open(); try { } finally { if (in != null) { in.close(); } } }
  void b10() { InputStream in = open(); try { } finally { if (x()) { in.close(); } } }
  void b11() { InputStream in = open(); try { try { } finally { in.close(); } } finally { } }
  void b12() { InputStream in = open(); in.read(); try { } finally { in.close(); } }
  void b13() { InputStream in = open(); use(in); try { } finally { in.close(); } }
  void b14() { InputStream in = open(); if (x()) return; try { } finally { in.close(); } }
  void b15() { InputStream in = open(); int z = x() ? 1 : 2; try { } finally { in.close(); } }
  void b16() { InputStream in = open(); InputStream in2 = open(); try { } finally { in.close(); in2.close(); } }
  void b17() { InputStream in = open(); try { } finally { for (;;) in.close(); } }
  void b18() { InputStream in = open(); try { } finally { (in).close(); } }
  void b19() { InputStream in = open(); try { } finally { Runnable r = () -> in.close(); } }
  void b20() { InputStream in = open(); try { } finally { in.closeAll(); } }
  void b21() { InputStream in = open(); try { } finally { in.close(1); } }
  void b22() { InputStream in = open(); try { } finally { this.close(in); } }
  void b23() { InputStream in = open(); try { } finally { oth.close(in); } }
  void b24() { InputStream in = open(); try { } finally { cleanup(new BufferedInputStream(in)); } }
  void b25() { InputStream in = open(); try { } finally { closeQuietly(open(), in); } }
  void b26() { InputStream in = open(); try { } finally { closeQuietly(in, open()); } }
  void b27() { InputStream in = open(); try { } finally { Optional.of(in).ifPresent(InputStream::close); } }
  void b28() { InputStream in = open(); try { } finally { close(); } }
  void b29() { InputStream in = null; try { in = open(); } finally { in.close(); } }
  void b30() { InputStream in; try { in = open(); } finally { fld.close(); } }
  void b31() { try { InputStream in = open(); } finally { fld.close(); } }
  void b32() { if (x()) { InputStream in = open(); try { } finally { in.close(); } } }
  void b33() { InputStream in = open(); if (x()) { try { } finally { in.close(); } } }
  void b34() { InputStream in = open(); while (x()) { try { } finally { in.close(); } } }
  void b35() { InputStream in = open(); try { } catch (Exception e) { } finally { in.close(); } }
  void b36() { InputStream in = open(); try (Reader r = null) { } finally { in.close(); } }
  void b37() { InputStream in = open(); try (InputStream b = in) { } }
  void b38() { InputStream in = open(); try (InputStream b = wrap(in)) { } }
  void b39() { InputStream in = open(); try (InputStream b = new A(new B(in))) { } }
  void b40() { InputStream in = open(); try (InputStream b = new A(1, in)) { } }
  void b41() { InputStream in = open(); in.read(); try (InputStream b = new A(in)) { } }
  void b42() { InputStream in = open(); if (x()) try (InputStream b = new A(in)) { } }
  void b43() { InputStream in = open(); try (InputStream b = in.sub()) { } }
  void b44() { InputStream in = open(); try (InputStream b = x() ? in : null) { } }
  void b45() { InputStream in = open(); in.read(); try (in) { } }
  void b46() { InputStream in; in = open(); try (in) { } }
  void b47() { InputStream in = null; try (InputStream b = new A(in)) { } }
  void b48() { InputStream in = open(); try (InputStream b = wrap(open()); InputStream c = wrap(in)) { } }
  InputStream c1() { InputStream in = open(); if (x()) return in; return null; }
  InputStream c2() { InputStream in = open(); return x() ? in : null; }
  InputStream c3() { InputStream in = open(); return wrap(in); }
  InputStream c4() { InputStream in = open(); return new A(new B(in)); }
  InputStream c5() { InputStream in = open(); InputStream o = new A(in); return o; }
  InputStream c6() { InputStream in = open(); InputStream o = in; return o; }
  InputStream c7() { InputStream in = open(); return in.sub(); }
  InputStream c8() { InputStream in = open(); return (InputStream) in; }
  InputStream c9() { InputStream in = open(); return (in); }
  Object c10() { InputStream in = open(); Object o = in; return o; }
  Object c11() { InputStream in = open(); Runnable r = () -> { return in; }; return 1; }
  Object c12() { InputStream in = open(); return Optional.of(in); }
  Object c13() { InputStream in = open(); return new Object() { void m() { in.read(); } }; }
  int c14() { InputStream in = open(); return in.read(); }
  Object c15() { InputStream in = null; in = open(); return in; }
  Object c16() { InputStream in = open(); return new InputStream[] {in}; }
  Object c17() { InputStream in = open(); return new A(1, in); }
  Object c18() { InputStream in = open(); A a = new A(); a.set(in); return a; }
  Object c19() { InputStream in = open(); throw new E(in); }
  Object c20() { InputStream in = open(); return new A(in.sub()); }
  Object c21() { InputStream in = open(); return new A(wrap(in)); }
  Object c22() { InputStream in = open(); return new A(x() ? in : null); }
  boolean x() { return true; } InputStream open() { return null; } InputStream wrap(InputStream i) { return i; } void use(Object o) { } void closeQuietly(Closeable c) { } void closeQuietly(Closeable c, Closeable d) { } void close(Closeable c) { } void close() { }
  void cleanup(InputStream z) { try { } finally { z.close(); } } void cleanupNo(InputStream z) { } void other(int a, InputStream z) { z.close(); }
}
class A extends InputStream { } class B extends InputStream { }
