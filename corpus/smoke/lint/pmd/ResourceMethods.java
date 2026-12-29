import java.io.*;
import java.util.*;
import java.sql.*;
import javax.servlet.http.HttpServletResponse;
import jakarta.servlet.ServletRequest;
class ResourceMethods { InputStream fld; ResourceMethods oth; boolean flag; int z;
  void m1(Foo x, HttpServletResponse r, ServletRequest q, jakarta.servlet.http.HttpServletRequest h) { Reader a = x.getReader(); Writer b = r.getWriter(); Reader c = q.getReader(); InputStream d = q.getInputStream(); Reader e = h.getReader(); Reader f = getReader(); Reader g = oth.getReader(); Reader i = x.y().getReader(); Reader j = new BufferedReader(q.getReader()); OutputStream k = r.getOutputStream(); InputStream l = h.getInputStream(); }
  Reader getReader() { return null; }
  void n1() { InputStream in = open(); in.close(); }
  void n2() { InputStream in = open(); x(); in.close(); }
  void n3() { InputStream in = open(); closeQuietly(in); }
  void n4() { InputStream in = open(); try { in.close(); } catch (E e) { } }
  void n5() { InputStream in = open(); if (x()) in.close(); }
  void n6() { InputStream in = open(); f(() -> in.close()); }
  void n7() { InputStream in = open(); cleanup(in); }
  void n8() { InputStream in = open(); close(in); }
  void n9() { InputStream in = open(); try { } finally { closeQuietly(in); } }
  void n10() { InputStream in = open(); try { } finally { closeQuietly(1, in); } }
  void n11() { InputStream in = open(); try { } finally { IOUtils.closeQuietly(in); } }
  void n12() { InputStream in = open(); try { } finally { my.a.IOUtils.closeQuietly(in); } }
  void n13() { InputStream in = open(); try { } finally { cleanup(in); } }
  void n14() { InputStream in = open(); in = open(); in.close(); }
  void n15() { InputStream in = open(); return; }
  void n16() { InputStream in = open(); try { x(); } catch (E e) { in.close(); } }
  void n17() { try (InputStream a = open()) { InputStream in = new A(a); in.close(); } }
  void n18() { InputStream in = open(); x(); try { } finally { in.close(); } }
  void o1() { InputStream in = open(); try { } finally { c2(in); } }
  void o2() { InputStream in = open(); try { } finally { c3(in); } }
  void o3() { InputStream in = open(); try { } finally { c4(in); } }
  void o4() { InputStream in = open(); try { } finally { c5(in); } }
  void o5() { InputStream in = open(); try { } finally { ResourceMethods.c2(in); } }
  void o6() { InputStream in = open(); try { } finally { oth.c2(in); } }
  void o7() { InputStream in = open(); try { } finally { c2(in, 1); } }
  void o8() { InputStream in = open(); try { } finally { c6(in); } }
  void o9() { InputStream in = open(); try { } finally { c7(in); } }
  void o10() { InputStream in = open(); try { } finally { c8(1, in); } }
  void c2(InputStream z) { if (z != null) { try { z.close(); } catch (IOException e) { } } }
  void c3(InputStream z) { if (flag) { z.close(); } }
  void c4(InputStream z) { close(z); }
  void c5(InputStream z) { c2(z); }
  void c6(InputStream z) { c7(z); }
  void c7(InputStream... z) { for (InputStream i : z) i.close(); }
  void c8(int a, InputStream z) { fld.close(); }
  boolean x() { return true; } InputStream open() { return null; } InputStream wrap(Object i) { return i; } void cleanup(InputStream z) { } void close(Object o) { } void f(Object p) { }
}
class A extends InputStream { } class E extends Exception { }
