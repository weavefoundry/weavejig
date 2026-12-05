package pmd;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileReader;
import java.io.InputStream;
import java.io.PrintStream;
import java.lang.reflect.AccessibleObject;
import java.lang.reflect.Field;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.net.URLEncoder;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;
import java.security.PrivilegedAction;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Collection;
import java.util.Date;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Hashtable;
import java.util.List;
import java.util.Map;
import java.util.Stack;
import java.util.Vector;

/** Probes for the rules about uses of JDK classes. */
class JdkUsage {
  private static final String UTF8 = "UTF-8";
  private static final int[] EMPTY = {};

  private int[] values = new int[3];
  private String[] names;

  // LooseCoupling
  private HashMap<String, Integer> counts = new HashMap<>();
  private Map<String, Integer> fine = new HashMap<>();

  HashSet<String> set(ArrayList<String> list) {
    return new HashSet<>(list);
  }

  // UseVarargs
  void lastArray(String name, Object[] args) {}

  void lastVarargs(String name, Object... args) {}

  void lastBytes(byte[] bytes) {}

  // UseConcurrentHashMap
  Map<String, String> map() {
    Map<String, String> plain = new HashMap<>();
    return plain;
  }

  // ReplaceJavaUtilDate and ReplaceJavaUtilCalendar
  Date when() {
    Calendar calendar = Calendar.getInstance();
    return new Date();
  }

  // UseShortArrayInitializer
  void arrays() {
    int[] a = new int[] {1, 2};
    int[] b = {1, 2};
    List<?>[] c = new List<?>[] {};
  }

  // UseProperClassLoader
  ClassLoader loader() {
    return getClass().getClassLoader();
  }

  // SystemPrintln
  void print() {
    System.out.println("x");
    System.err.print("y");
  }

  // ArrayIsStoredDirectly
  void store(String[] given) {
    this.names = given;
  }

  // MethodReturnsInternalArray
  int[] values() {
    return values;
  }

  int[] empty() {
    return EMPTY;
  }

  // AvoidThreadGroup
  void groups(Thread thread) {
    ThreadGroup group = new ThreadGroup("g");
    ThreadGroup other = thread.getThreadGroup();
    ThreadGroup declared = group;
  }

  // DoNotCallGarbageCollectionExplicitly
  void gc(Runtime runtime) {
    System.gc();
    Runtime.getRuntime().gc();
    System.runFinalization();
    runtime.gc();
  }

  // OptimizableToArrayCall and ClassCastExceptionWithToArray
  void toArrays(Collection<Integer> c, List<String> l) {
    Integer[] a = c.toArray(new Integer[c.size()]);
    Integer[] b = c.toArray(new Integer[0]);
    String[] d = l.toArray(new String[l.size()]);
    Integer[] e = (Integer[]) c.toArray();
    Object[] f = (Object[]) c.toArray();
    Integer[] g = (Integer[]) c.toArray(new Integer[0]);
  }

  // InstantiationToGetClass
  void classes() {
    Class<?> a = new JdkUsage().getClass();
    Class<?> b = new ArrayList<String>() {}.getClass();
    Class<?> c = JdkUsage.class;
  }

  // AvoidAccessibilityAlteration
  <T extends AccessibleObject> void access(Field field, T member, AccessibleObject[] all)
      throws Exception {
    field.setAccessible(true);
    field.setAccessible(false);
    member.setAccessible(true);
    AccessibleObject.setAccessible(all, true);
    new PrivilegedAction<Void>() {
      @Override
      public Void run() {
        field.setAccessible(true);
        return null;
      }
    };
  }

  // AvoidFileStream
  void streams(File file) throws Exception {
    InputStream in = new FileInputStream(file);
    new FileReader(file).close();
  }

  // ReplaceJavaUtilVector and ReplaceHashtableWithMap
  void legacy() {
    Vector<String> vector = new Vector<>();
    Stack<String> stack = new Stack<>();
    Hashtable<String, String> table = new Hashtable<>();
  }

  // PrimitiveWrapperInstantiation
  void wrappers() {
    Integer a = new Integer(1);
    Boolean b = new Boolean(true);
    Boolean c = Boolean.valueOf(true);
    Boolean d = Boolean.valueOf("false");
    Integer e = Integer.valueOf(1);
  }

  // BigIntegerInstantiation
  void bigs() {
    BigInteger a = new BigInteger("0");
    BigInteger b = new BigInteger("2");
    BigInteger c = new BigInteger("3");
    BigDecimal d = new BigDecimal(10);
    BigDecimal e = new BigDecimal("1.");
    BigDecimal f = new BigDecimal("2");
  }

  // UseStandardCharsets
  void charsets(String s, ByteArrayOutputStream out) throws Exception {
    Charset a = Charset.forName("UTF-8");
    Charset b = Charset.forName(UTF8);
    Charset c = Charset.forName("windows-1252");
    byte[] d = s.getBytes("ISO-8859-1");
    byte[] e = s.getBytes(StandardCharsets.UTF_8);
    String f = out.toString("UTF-16");
    String g = URLEncoder.encode(s, "UTF-8");
    PrintStream h = new PrintStream(out, true, "US-ASCII");
    String i = new String(d, "UTF-8");
  }

  // OverridingThreadRun
  static class Worker extends Thread {
    @Override
    public void run() {}
  }

  static class Runner implements Runnable {
    @Override
    public void run() {}
  }

  void threads() {
    new Thread() {
      @Override
      public void run() {}
    }.start();
  }
}
