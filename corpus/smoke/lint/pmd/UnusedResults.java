package a;
import java.util.*;
import java.util.stream.*;
import java.io.*;
import javax.annotation.CheckReturnValue;
class UnusedResults { String s; List<String> l; Map<String, String> m;
  void a() throws Exception {
    s.trim();
    s.trim().length();
    l.get(0);
    Runnable r = () -> s.trim();
    Runnable r2 = () -> { s.trim(); };
    Runnable r3 = s::trim;
    java.util.function.Supplier<String> r4 = () -> s.trim();
    assertThrows(() -> s.trim());
    for (s.trim(); ; s.trim()) { }
  }
  void b() throws Exception {
    try { s.trim(); } catch (Exception e) { }
    try { s.trim(); fail(); } catch (Exception e) { }
    try { l.get(0); fail(); } catch (IndexOutOfBoundsException e) { }
    toString();
    this.toString();
    super.toString();
    hashCode();
    getClass();
    new Object().toString();
    new UnusedResults().toString();
    new UnusedResults().equals(null);
    Objects.toString(null);
    s.getClass();
    Objects.requireNonNull(s);
    UnusedResults.class.getConstructor();
    UnusedResults.class.getConstructor(String.class);
    UnusedResults.class.getMethod("a");
    l.stream().map(x -> x);
    l.stream().forEach(x -> { });
    l.stream().peek(x -> { });
    l.stream().toList();
    l.stream().close();
    l.stream().onClose(null);
    l.stream().iterator();
    l.stream().parallel();
    l.isEmpty(); l.size(); l.add(""); l.subList(0, 1); m.containsKey("a"); m.isEmpty(); m.size();
    new M().get("a"); new M().size(); new L().get(0); new L().size(); new L().isEmpty(); new L().iterator();
    new L().getX(); new M().getOrDefault("a", "b"); new M().isEmpty();
    switch (1) { case 1 -> s.trim(); default -> l.get(1); }
    if (true) s.trim(); else s.trim();
    int q = switch (1) { case 1 -> l.size(); default -> l.size(); };
  }
  void c(InputStream in, Reader rd, I i, FileInputStream f, byte[] b, java.util.concurrent.atomic.AtomicInteger ai, RandomAccessFile raf, java.util.zip.ZipInputStream z, Is is) throws IOException {
    in.read(); in.read(b); in.read(b, 0, 1); in.skip(1); in.available(); in.readNBytes(1); in.transferTo(null); in.markSupported();
    rd.read(); rd.read(new char[1]); rd.skip(1);
    f.read(b); f.skip(3); is.read(b); is.skip(1L); is.skip(1); is.read(b, 0, 1); is.read();
    ai.get(); ai.getAndIncrement(); ai.getAndAdd(1); ai.getPlain(); ai.intValue(); ai.getAcquire();
    raf.read(b); raf.skipBytes(1); raf.getFilePointer(); z.getNextEntry(); raf.length();
    i.crv(); i.none(); i.ci(); i.pure(); i.pure2(); i.pure3(); J.inJ(); J.ignorable(); new J(); K.k(); i.mine(); i.nn();
  }
  void d(Integer i, StringBuilder sb, Iterator<String> it, Optional<String> o, Calendar cal, Thread t, java.util.concurrent.Future<String> f, java.util.concurrent.ExecutorService ex, java.sql.ResultSet rs, Process p, Runtime rt, Random rnd) throws Exception {
    i.intValue(); i.toString(); Integer.valueOf(1); Integer.parseInt("1"); Integer.toString(1); i.compareTo(1); sb.toString(); sb.append(""); sb.length(); sb.charAt(0); it.next(); it.hasNext();
    o.get(); o.isPresent(); o.map(x -> x); o.orElseThrow(); cal.getTime(); cal.getTimeInMillis(); cal.get(1); t.getName(); t.isInterrupted(); Thread.interrupted(); f.get(); f.isDone(); rs.next(); rs.getString(1); rs.getMetaData();
    p.getInputStream(); rt.totalMemory(); Runtime.getRuntime(); rnd.nextInt(); ClassLoader.getSystemClassLoader(); System.getProperty("a"); System.getProperties(); System.getenv(); System.getenv("a"); System.lineSeparator(); String.valueOf(1); String.format(""); String.join("", ""); Arrays.asList(1); List.of(); Collections.emptyList(); Class.forName("x");
    s.chars().map(x -> x); IntStream.range(0, 1); Stream.of(1); Collectors.toList(); s.equals(""); l.equals(null); l.toString(); l.hashCode(); m.equals(m); m.entrySet(); m.values(); m.keySet();
    java.time.LocalDate.now(); java.time.LocalDate.now().plusDays(1); java.time.LocalDate.of(1, 1, 1); java.time.Duration.ofDays(1); java.time.Instant.now().toString(); java.time.LocalDate.MAX.getDayOfMonth();
    new Date().getTime(); new Date().toInstant(); new Date().before(null); new Date().compareTo(null); UUID.randomUUID(); UUID.randomUUID().toString(); 
  }
  static class M extends HashMap<String, String> { public String get(Object o) { return super.get(o); } public int size() { return 1; } }
  static class L extends ArrayList<String> { String getX() { return ""; } }
  static class Is extends InputStream { public int read() { return 1; } long skip(int x) { return 1; } }
  interface I { @CheckReturnValue int crv(); int none(); @com.google.errorprone.annotations.CanIgnoreReturnValue int ci(); @org.jetbrains.annotations.Contract(pure = true) int pure(); @org.checkerframework.dataflow.qual.Pure int pure2(); @org.jetbrains.annotations.Contract("_ -> new") int pure3(); @Mine.CheckReturnValue int mine(); @CheckReturnValue void nn(); }
  @interface Mine { @interface CheckReturnValue { } }
  @CheckReturnValue static class J { J() { } static int inJ() { return 1; } @com.google.errorprone.annotations.CanIgnoreReturnValue static int ignorable() { return 1; } static class K2 { static int k() { return 1; } } }
  static class K extends J { static int k() { return 1; } }
  void fail() { } void assertThrows(Runnable r) { }
}
