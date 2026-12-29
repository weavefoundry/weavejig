import java.io.*;
import java.util.*;
import java.util.concurrent.*;
class ResourcesInFinally { InputStream fld;
  void a1() throws Exception { Object o = new FileInputStream("x"); o.toString(); }
  void a2(InputStream p) { Object o = p; }
  void a3() { Object o = fld; }
  void a4() { Object o = null; o = fld; }
  void a5() { Object o = open(); }
  void a6() { Object o = open(); ((InputStream) o).close(); }
  void a7() { Object o = open(); try { } finally { ((InputStream) o).close(); } }
  void a8() { Serializable o = open(); }
  void a9() { Object o = (Object) open(); }
  void b1() { Object o = x() ? open() : null; }
  void b2() { Object o = new ByteArrayInputStream(null); }
  void b3() { Object o = new Object[] { open() }; }
  Object b4() { Object o = open(); return o; }
  void b5() { Unknown o = open(); }
  void b6() { Object o = open(); o = open(); }
  void b7() { Object o; o = open(); }
  void b8() { List<InputStream> o = null; InputStream i = open(), j = open(); }
  void b9() { InputStream[] o = { open() }; }
  void c1() { try { } finally { InputStream z = open(); z.close(); } }
  void c2() { try { } finally { InputStream z = null; z.close(); } }
  void c3() { try { } finally { InputStream z = open(); try { } finally { z.close(); } } }
  void c4(InputStream[] is) { try { } finally { for (InputStream i : is) i.close(); } }
  void c5(InputStream[] is) { for (InputStream i : is) i.close(); }
  void c6(InputStream[] is) { for (InputStream i : is) { try { } finally { i.close(); } } }
  void c7(InputStream[] is) { for (InputStream i : is) { i.read(); } }
  void c8() { try { InputStream z = open(); } finally { fld.close(); } }
  void c9() { for (InputStream i = open(); ; ) { i.read(); } }
  void d1() { try { } finally { InputStream z = open(); closeQuietly(z); close(z); } }
  void d2() { ExecutorService e = null; Object q = e; }
  InputStream open() { return null; }
}
