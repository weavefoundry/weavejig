package a;
import java.io.*;
import java.util.*;
import org.x.Foreign;
class CommentedDeclarations2 {
  int a; boolean b; String url; int URL2; List<String> l; private Integer boxed; static int st; int is; int get; int isc; boolean isd; int _u; int mName;
  public long getA() { return a; }
  public int getA(int x) { return a; }
  public static int getA2() { return 1; }
  public String getB() { return ""; }
  public boolean getB(String... x) { return b; }
  public String isB() { return ""; }
  public Boolean isUrl() { return true; }
  public String getUrl() { return url; }
  public String getURL() { return url; }
  public int getURL2() { return 1; }
  public int geta() { return a; }
  public int get() { return get; }
  public int is() { return is; }
  public int getIs() { return is; }
  public int getSt() { return st; }
  public static int getSt2() { return st; }
  public void getL() { }
  public Object getL2() { return l; }
  public int getBoxed() { return boxed; }
  public void setBoxed(int x) { boxed = x; }
  public void setA(String x) { }
  public void setA(int x, int y) { }
  public void setA() { }
  public int setB(boolean x) { return 1; }
  public void set(int x) { }
  public void seta(int a) { }
  public static void setSt(int x) { }
  public void a(int a) { this.a = a; }
  public boolean b() { return b; }
  public String a() { return ""; }
  public int l() { return 1; }
  public boolean hasB() { return b; }
  public boolean isIsd() { return isd; }
  public boolean isd() { return isd; }
  public int isc() { return isc; }
  public int isA() { return a; }
  public int getU() { return _u; }
  public int getName() { return mName; }
  public int getMName() { return mName; }
  protected int getAa() { return 1; }
  abstract static class S { public abstract int getQ(); int q; int inherited; }
  static class T extends S { public int getQ() { return 1; } public int getInherited() { return 1; } public int getOuter() { return 1; } public int getA() { return 1; } public String toString() { return ""; } public int hashCode(int q) { return 1; } public int compareTo(T t) { return 1; } }
  static class U extends Foreign { public void m() { } @Override public void n() { } public boolean equals(U u) { return true; } }
  static class V implements Runnable, Comparable<V>, Comparator<String> { public void run() { } public int compareTo(V v) { return 1; } public int compare(String a, String b) { return 1; } public int compare(Object a, Object b) { return 1; } }
  static class W<X> implements Comparator<X>, Foreign { public int compare(X a, X b) { return 1; } public void close() { } }
  static class X1 extends AbstractList<String> { public String get(int i) { return ""; } public int size() { return 0; } public boolean add(String s) { return true; } protected void removeRange(int a, int b) { } public void other() { } }
  interface Y extends Closeable { void close(); void c2(); int getZ(); }
  record R(int a) { public int getA() { return a; } public int a() { return 1; } public String toString() { return ""; } }
  record R2(int a) implements Runnable { public void run() { } public int getA() { return 1; } public int geta() { return 1; } }
  enum E implements Runnable { P { public void run() { } public void z() { } }; public void run() { } int e; public int getE() { return e; } }
  Object o = new Object() { int k; public int getK() { return k; } public void foo() { } public String toString() { return ""; } };
  private void pv() { } static class Pv extends CommentedDeclarations2 { public void pv() { } public int getA() { return 1; } public int getUnk() { return 1; } private static final long serialVersionUID = 1; long serialVersionUID2; public static long serialPersistentFields; }
  static class Sv { static long serialVersionUID; } static class Sv2 { static final int serialVersionUID = 1; } static class Sv3 { long serialVersionUID; } static class Sv4 { private static final ObjectStreamField serialPersistentFields = null; } static class Sv5 { static final long x = 1, serialVersionUID = 1; } static class Sv6 { private final static ObjectStreamField serialPersistentFields[] = null; }
}
