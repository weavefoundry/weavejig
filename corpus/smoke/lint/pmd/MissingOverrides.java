package a;
import java.util.*;
interface I { void a(); int b(String s); default void c() { } static void d() { } boolean equals(Object o); }
abstract class Ab implements I { public void a() { } abstract void e(); protected void f() { } static void g() { } private void h() { } void p() { } }
class C1 extends Ab { public int b(String s) { return 1; } void e() { } protected void f() { } static void g() { } private void h() { } public void c() { } public void a() { } void a(int x) { } void p() { } }
class C2 { public String toString() { return ""; } public boolean equals(Object o) { return true; } public int hashCode() { return 1; } protected Object clone() { return null; } protected void finalize() { } public boolean equals(C2 o) { return true; } }
class C3 implements Comparator<String>, Runnable, Comparable<C3> { public int compare(String a, String b) { return 1; } public void run() { } public int compareTo(C3 o) { return 0; } }
class C4 implements Comparable { public int compareTo(Object o) { return 0; } }
class C5 implements Comparator { public int compare(Object a, Object b) { return 1; } }
class C6 implements Comparator { public int compare(String a, String b) { return 1; } }
enum E1 implements I { A { public void a() { } public int b(String s) { return 0; } }; public void a() { } public int b(String s) { return 1; } public String toString() { return ""; } }
record R1(int a) implements I { public void a() { } public int b(String s) { return 1; } public int hashCode() { return 1; } }
record R2(int a) { public int a() { return a; } }
interface J1 extends I { void a(); boolean equals(Object o); int hashCode(); String toString(); }
interface J2 { boolean equals(Object o); int hashCode(); }
class C7 { Object o = new Runnable() { public void run() { } public String toString() { return ""; } void x() { } }; Object p = new Ab() { public void a() { } public int b(String s) { return 1; } void e() { } }; }
class G<T> { void a(T t) { } void b(List<T> t) { } <X> void c(X x) { } T d() { return null; } void e(T... t) { } }
class G1 extends G<String> { void a(String t) { } void b(List<String> t) { } <Y> void c(Y x) { } String d() { return null; } void e(String... t) { } }
class G2<Q> extends G<Q> { void a(Q t) { } void b(List<Q> t) { } void a(Object t) { } }
class G3 extends G { void a(Object t) { } void b(List t) { } }
class G4 extends G<String> { void a(Object t) { } void b(List t) { } void c(Object x) { } void e(String[] t) { } }
class U1 extends Unknown { public void a() { } public String toString() { return ""; } public void b() { } }
class U2 implements Unknown2 { public void run() { } public String toString() { return ""; } }
class U3 extends Unknown implements Runnable { public void run() { } }
class T1 extends Thread { public void run() { } public void interrupt() { } void start(int a) { } }
class L1 extends AbstractList<String> { public String get(int i) { return null; } public int size() { return 0; } public boolean add(String s) { return true; } public void add(int i, String s) { } public Iterator<String> iterator() { return null; } public <T> T[] toArray(T[] a) { return a; } public Object[] toArray() { return null; } }
class M1 extends HashMap<String, Integer> { public Integer get(Object k) { return null; } public Integer get(String k) { return null; } protected boolean removeEldestEntry(Map.Entry<String, Integer> e) { return false; } public Integer put(String k, Integer v) { return v; } }
class Outer { void x() { } class Inner extends Outer { void x() { } } static class N extends C1 { void e() { } public void a() { } void h() { } } }
class V1 { private void a() { } static void b() { } final void c() { } } class V2 extends V1 { void a() { } void b() { } }
class An { @Override public String toString() { return ""; } @java.lang.Override public int hashCode() { return 1; } }
class Th extends Exception { public String getMessage() { return ""; } public synchronized Throwable fillInStackTrace() { return this; } public Throwable getCause() { return null; } }
class In extends java.io.InputStream { public int read() { return 1; } public int read(byte[] b) { return 1; } public void close() { } public int read(byte b[], int o, int l) { return 1; } }
