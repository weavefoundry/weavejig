import java.io.*;
import java.util.*;
import java.util.stream.*;
import java.sql.*;
import static org.mockito.Mockito.mock;
class ResourceKinds<F extends InputStream> { InputStream fld; ResourceKinds oth; boolean flag; int z;
  void k1() { InputStream in = open(); if (flag) { x(); int q = 1; } try { } finally { in.close(); } }
  void k2() { InputStream in = open(); x(z = 1); try { } finally { in.close(); } }
  void k3() { InputStream in = open(); try { int q = 1; } catch (E e) { } try { } finally { in.close(); } }
  void k4() { InputStream in = open(); { x(); z = 1; } try { } finally { in.close(); } }
  void k5() { InputStream in = open(); synchronized (this) { z = 1; } try { } finally { in.close(); } }
  void k6() { InputStream in = open(); if (flag) { if (flag) { z = 1; } } try { } finally { in.close(); } }
  void k7() { InputStream in = open(); if (flag) { return; } else { z = 1; } try { } finally { in.close(); } }
  void k8() { InputStream in = open(); f(() -> { z = 1; }); try { } finally { in.close(); } }
  void k9() { InputStream in = open(); if (flag = true) { return; } try { } finally { in.close(); } }
  void k10() { InputStream in = open(); try (InputStream q = open()) { } try { } finally { in.close(); } }
  void k11() { InputStream in = open(); class L { void m() { int q = 1; } } try { } finally { in.close(); } }
  void k12() { InputStream in = open(); while (flag) { x(); z = 1; } try { } finally { in.close(); } }
  void k13() { InputStream in = open(); switch (z) { case 1: x(); } try { } finally { in.close(); } }
  void k14() { InputStream in = open(); throw new E(); try { } finally { in.close(); } }
  void k15() { InputStream in = open(); int y = 1; x(); int w = 1; try { } finally { in.close(); } }
  void k16() { InputStream in = open(); z = 1; x(); try { } finally { in.close(); } }
  void k17() { InputStream in = open(); if (flag) z = 1; else x(); try { } finally { in.close(); } }
  void l1() { F in = open(); }
  <T extends Closeable> void l2() { T in = open(); }
  <T> void l3() { T in = open(); }
  void l4() { InputStream m = mock(InputStream.class); Reader r = org.mockito.Mockito.mock(Reader.class); Reader r2 = Mockito.mock(Reader.class); }
  void l5(javax.servlet.http.HttpServletRequest rq, javax.servlet.ServletResponse rs) { InputStream m = rq.getInputStream(); Reader r = rq.getReader(); PrintWriter w = rs.getWriter(); OutputStream o = rs.getOutputStream(); }
  void l6() { Stream<String> s = Stream.of("a"); Stream<java.nio.file.Path> t = java.nio.file.Files.lines(null); DoubleStream d = null; LongStream l = null; BaseStream<String, Stream<String>> b = null; }
  void l7() { CharArrayWriter c = null; CharArrayReader r = null; ByteArrayInputStream b = null; StringBufferInputStream sb = null; PipedWriter pw = null; }
  void l8() { My m = new My(); MyS s = new MyS(); MyBa ba = new MyBa(); OutputStream o = new MyBa(); Iface i = null; ImplUnk u = null; }
  void l9() { Connection c = null; PreparedStatement p = null; CallableStatement cs = null; ResultSet r = null; RowId id = null; javax.sql.DataSource ds = null; javax.sql.PooledConnection pc = null; Savepoint sp = null; }
  void l10() { BufferedReader b = new BufferedReader(new StringReader("a")); BufferedReader c = new BufferedReader(new InputStreamReader(new ByteArrayInputStream(null))); BufferedOutputStream d = new BufferedOutputStream(new ByteArrayOutputStream()); PrintStream e = new PrintStream(new ByteArrayOutputStream(), true); PrintStream f = new PrintStream(true, new ByteArrayOutputStream()); }
  void l11() { ByteArrayOutputStream s = new ByteArrayOutputStream(); BufferedReader c = new BufferedReader(new InputStreamReader(s)); InputStream w = wrap(s); InputStream x = wrap(new ByteArrayOutputStream()); InputStream y = (InputStream) new ByteArrayInputStream(null); InputStream z = flag ? new ByteArrayInputStream(null) : null; InputStream v = flag ? s : null; Closeable u = s; }
  void l12() { InputStream in, in2 = open(); in = new ByteArrayInputStream(null); }
  void l13() { InputStream[] a = null; List<InputStream> b = null; Optional<InputStream> c = null; }
  void l14(java.util.zip.ZipFile z, java.util.jar.JarFile j) { InputStream i = z.getInputStream(null); java.util.zip.ZipFile z2 = new java.util.zip.ZipFile("a"); }
  void l15() { java.util.concurrent.ExecutorService e = null; java.net.Socket s = null; java.nio.channels.FileChannel f = null; Formatter fm = null; Timer t = null; java.util.concurrent.ForkJoinPool p = java.util.concurrent.ForkJoinPool.commonPool(); }
  void l16(Object p) { if (p instanceof InputStream i) { } switch (p) { case InputStream j -> { } default -> { } } }
  int l17() { InputStream in = open(); int r = in.read(); in.close(); return r; }
  void l18() { new Thread() { public void run() { InputStream in = open(); } }; }
  static void l19() { InputStream in = open(); try { in.read(); } catch (IOException e) { throw e; } finally { in.close(); } }
  boolean x() { return true; } InputStream open() { return null; } InputStream wrap(Object i) { return i; } int use2(Object o) { } int[] arr; void close(Object o) { } void f(Object p) { }
  static class My implements AutoCloseable { public void close() { } } static class MyS extends StringWriter { } static class MyBa extends ByteArrayOutputStream { } interface Iface extends Closeable { } static class ImplUnk extends Unk { public void close() { } }
}
class A extends InputStream { } class B extends InputStream { } class E extends Exception { }
record Rr(InputStream p) { Rr { InputStream q = p; InputStream z = null; } }
enum En { X { void m() { InputStream in = null; } }; void m() { InputStream in = null; } }
interface Ii { default void m() { InputStream in = null; } }
