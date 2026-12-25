import java.io.*;
import java.sql.*;
import java.util.*;
import java.util.stream.*;
class Resources { InputStream fld; Connection cf;
  void a1() throws Exception { InputStream in = new FileInputStream("a"); }
  void a2() throws Exception { InputStream in = new FileInputStream("a"); in.close(); }
  void a3() throws Exception { InputStream in = new FileInputStream("a"); try { in.read(); } finally { in.close(); } }
  void a4() throws Exception { InputStream in = null; try { in = new FileInputStream("a"); in.read(); } finally { if (in != null) in.close(); } }
  void a5() throws Exception { InputStream in = new FileInputStream("a"); try { in.read(); in.close(); } catch (IOException e) { } }
  void a6() throws Exception { InputStream in = new FileInputStream("a"); try { in.read(); } catch (IOException e) { in.close(); } }
  InputStream a7() throws Exception { InputStream in = new FileInputStream("a"); return in; }
  InputStream a8() throws Exception { InputStream in = new FileInputStream("a"); return new BufferedInputStream(in); }
  void a9() throws Exception { InputStream in = new FileInputStream("a"); fld = in; }
  void a10() throws Exception { InputStream in = new FileInputStream("a"); use(in); }
  void a11() throws Exception { try (InputStream in = new FileInputStream("a")) { } }
  void a12() throws Exception { InputStream in = new FileInputStream("a"); try (in) { } }
  void a13() throws Exception { InputStream in = new FileInputStream("a"); try (InputStream b = new BufferedInputStream(in)) { } }
  void a14() throws Exception { InputStream in = null; }
  void a15() throws Exception { InputStream in; }
  void a16(InputStream p) throws Exception { InputStream in = p; }
  void a17(InputStream p) throws Exception { InputStream in = new BufferedInputStream(p); }
  void a18() throws Exception { InputStream in = fld; }
  void a19() throws Exception { InputStream in = this.fld; }
  void a20() throws Exception { InputStream in = open(); }
  void a21() throws Exception { InputStream in = Resources.sopen(); }
  void a22(InputStream p) throws Exception { p.read(); }
  void a23() throws Exception { new FileInputStream("a"); }
  void a24() throws Exception { new FileInputStream("a").read(); }
  void a25() throws Exception { fld = new FileInputStream("a"); }
  void a26() throws Exception { ByteArrayOutputStream b = new ByteArrayOutputStream(); }
  void a27() throws Exception { OutputStream b = new ByteArrayOutputStream(); }
  void a28() throws Exception { StringReader b = new StringReader("a"); }
  void a29() throws Exception { StringWriter b = new StringWriter(); }
  void a30() throws Exception { PrintWriter b = new PrintWriter(new StringWriter()); }
  void a31() throws Exception { StringWriter s = new StringWriter(); PrintWriter b = new PrintWriter(s); }
  void a32() throws Exception { Writer s = new StringWriter(); PrintWriter b = new PrintWriter(s); }
  void a33() throws Exception { InputStream s = new ByteArrayInputStream(new byte[0]); Reader b = new InputStreamReader(s); }
  void a34() throws Exception { Stream<String> s = Stream.of("a"); IntStream i = IntStream.range(0, 1); BaseStream<?, ?> bs = i; }
  void a35() throws Exception { Scanner s = new Scanner(System.in); Scanner s2 = new Scanner("a"); }
  void a36() throws Exception { Connection c = DriverManager.getConnection("a"); Statement s = c.createStatement(); ResultSet r = s.executeQuery("a"); }
  void a37() throws Exception { Connection c = DriverManager.getConnection("a"); Statement s = c.createStatement(); ResultSet r = s.executeQuery("a"); r.close(); s.close(); c.close(); }
  void a38() throws Exception { InputStream a = new FileInputStream("a"), b = new FileInputStream("a"); a.close(); }
  void a39() throws Exception { final InputStream a = new FileInputStream("a"); Runnable r = () -> { try { a.close(); } catch (IOException e) { } }; }
  void a40() throws Exception { InputStream a = new FileInputStream("a"); a = new FileInputStream("b"); a.close(); }
  void a41() throws Exception { InputStream a = new FileInputStream("a"); a.close(); a = new FileInputStream("b"); a.close(); }
  void a42() throws Exception { InputStream a = new FileInputStream("a"); closeQuietly(a); }
  void a43() throws Exception { InputStream a = new FileInputStream("a"); close(a); }
  void a44() throws Exception { InputStream a = new FileInputStream("a"); Util.close(a); }
  void a45() throws Exception { InputStream a = new FileInputStream("a"); IOUtils.closeQuietly(a); }
  void a46() throws Exception { InputStream a = new FileInputStream("a"); if (x()) return; a.close(); }
  void a47() throws Exception { InputStream a = new FileInputStream("a"); if (x()) a.close(); }
  void a48() throws Exception { List<InputStream> l = new ArrayList<>(); InputStream a = new FileInputStream("a"); l.add(a); }
  void a49() throws Exception { InputStream[] a = {new FileInputStream("a")}; }
  void a50() throws Exception { InputStream a = new FileInputStream("a"); InputStream b = a; b.close(); }
  void a51() throws Exception { InputStream a = new FileInputStream("a"); InputStream b = new BufferedInputStream(a); b.close(); }
  void a52() throws Exception { InputStream a = (InputStream) new FileInputStream("a"); }
  void a53() throws Exception { InputStream a = x() ? new FileInputStream("a") : null; }
  void a54() throws Exception { InputStream a = x() ? null : fld; }
  void a55() throws Exception { var a = new FileInputStream("a"); }
  void a56() throws Exception { Closeable a = () -> { }; AutoCloseable b = this::x; }
  void a57() throws Exception { InputStream a = new InputStream() { public int read() { return 1; } }; }
  void a58() throws Exception { InputStream in = System.in; PrintStream o = System.out; }
  void a59() throws Exception { for (InputStream i : new ArrayList<InputStream>()) { } }
  void a60() throws Exception { for (InputStream i = new FileInputStream("a"); ; ) { } }
  Resources() throws Exception { InputStream in = new FileInputStream("a"); }
  { InputStream in = null; in = open(); }
  Runnable r = () -> { InputStream in = sopen(); };
  boolean x() { return true; } InputStream open() { return null; } static InputStream sopen() { return null; } void use(Object o) { } void closeQuietly(Closeable c) { } void close(Closeable c) { }
}
