package a;
import java.util.*;
class UnusedResults2 {
  static class Ex extends Exception implements Comparable<Ex>, CharSequence { public String getMessage() { return ""; } public String getOther() { return ""; } public int compareTo(Ex o) { return 0; } public int length() { return 0; } public char charAt(int i) { return 0; } public CharSequence subSequence(int a, int b) { return null; } public boolean isEmpty() { return true; } }
  static class No { int compareTo(No o) { return 0; } boolean equals(No o) { return true; } int size() { return 1; } int hashCode(int a) { return a; } String getFoo() { return null; } boolean isX() { return true; } }
  enum E { A; String getD() { return ""; } }
  record R(String s, int getA) { }
  static class T extends Thread { void m() { getName(); super.getName(); isAlive(); getContextClassLoader(); currentThread().getName(); } }
  static class Loc extends ThreadLocal<String> { }
  static class It implements Iterable<String> { public Iterator<String> iterator() { return null; } int k() { iterator(); return 1; } }
  static class C2 extends AbstractList<String> { public int size() { return 0; } public String get(int i) { return null; } void m() { size(); get(1); contains(null); isEmpty(); modCount++; } }
  static class Cu extends java.util.concurrent.locks.AbstractQueuedSynchronizer { void m() { getState(); getQueueLength(); isHeldExclusively(); hasQueuedThreads(); } }
  static class Ld extends ClassLoader { void m() { getPackages(); getParent(); getResource("a"); getClassLoadingLock("a"); } }
  @SuppressWarnings("rawtypes") void m(Ex e, No n, R r, T t, Loc l, Map.Entry<String, String> en, CharSequence cs, List raw, Map rm, Collection<?> c, Object o, int[] a, Exception x, E ee, Comparable<String> co, Comparator<String> cm, Set<String> ss, Queue<String> qu, Deque<String> dq, SortedMap<String, String> sm, java.nio.file.Path pa, java.io.File fi, java.net.URL url, java.nio.ByteBuffer bb, String s, java.util.concurrent.locks.ReentrantLock rl, StringJoiner sj, StringBuilder sb, java.util.concurrent.atomic.AtomicReference<String> ar, java.util.concurrent.atomic.AtomicBoolean ab, java.util.concurrent.atomic.AtomicReferenceArray<String> ara) throws Exception {
    e.getMessage(); e.getOther(); e.compareTo(e); e.length(); e.isEmpty(); e.getCause(); e.toString();
    n.compareTo(n); n.equals(n); n.equals(o); n.size(); n.hashCode(1); n.getFoo(); n.isX();
    r.s(); r.getA(); r.toString(); t.getName(); l.get(); en.getKey(); en.getValue(); en.setValue("");
    cs.length(); cs.charAt(0); cs.isEmpty(); cs.toString(); raw.get(0); raw.size(); rm.get(""); c.contains(""); c.size(); c.iterator();
    o.toString(); o.getClass(); a.clone(); a.getClass(); a.toString(); a.equals(a); x.getMessage(); x.getStackTrace(); x.fillInStackTrace(); x.getSuppressed();
    ee.ordinal(); ee.name(); ee.compareTo(ee); ee.getDeclaringClass(); ee.toString(); ee.hashCode(); ee.getD(); co.compareTo(""); cm.compare("", ""); cm.reversed(); cm.equals(null);
    ss.contains(""); ss.size(); qu.peek(); qu.size(); dq.getFirst(); dq.getLast(); sm.get(""); sm.firstKey(); sm.isEmpty();
    pa.getFileName(); pa.toString(); pa.iterator(); pa.compareTo(pa); fi.getName(); fi.isFile(); fi.exists(); fi.getPath(); fi.length(); url.getHost(); url.toString(); bb.get(); bb.getInt(); bb.isReadOnly(); bb.compareTo(bb);
    s.length(); s.isEmpty(); s.isBlank(); s.toString(); s.concat(""); rl.isLocked(); rl.getHoldCount(); sj.toString(); sb.compareTo(sb); ar.get(); ar.getPlain(); ar.getAndSet(""); ab.getAndSet(true); ab.get(); ara.get(1); ara.getAcquire(1);
    Unknown.foo(); u.getName(); un(1).toString(); x.foo(); new Unknown().hashCode();
    ((String) o).trim(); (a == null ? s : s).trim(); "a".trim(); String.class.getName(); s.toString().trim(); s.valueOf(1); new String("a").intern(); new ArrayList<String>() { }.size();
    getClass().getName(); Map.Entry.comparingByKey(); label: s.trim(); synchronized (s.toString()) { } assert s.isEmpty(); s.isEmpty();;
  }
  @com.google.errorprone.annotations.CheckReturnValue static class Outer { int a() { return 1; } static class In { int b() { return 1; } } Outer c() { a(); new In().b(); d(); return this; } @com.google.errorprone.annotations.CanIgnoreReturnValue int d() { return 1; } void v() { v(); } }
  @com.google.errorprone.annotations.CanIgnoreReturnValue static class Ig { int a() { a(); return 1; } @com.google.errorprone.annotations.CheckReturnValue int b() { b(); return 1; } public String toString() { return ""; } void m() { toString(); super.toString(); } }
  static class Sub extends Outer { int a() { return 2; } void m() { a(); super.a(); c(); } }
  static class Mk { @CanIgnoreReturnValue public String toString() { return ""; } void m() { toString(); } @CheckReturnValue int z() { return 1; } void q() { z(); } }
}
