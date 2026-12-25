package a;
import java.io.*;
import java.util.*;
import java.util.function.*;
import org.x.Other;
interface I { }
class Plain { }
class Ser implements Serializable { }
class SubPlain extends Plain implements Serializable { Plain a; Ser b; I c; Unknown d; Other e; Object f; String g; int h; Integer i; Plain[] j; Ser[] k; int[] l; List<String> m; ArrayList<String> n; Map<String, Plain> o; HashMap<String, Plain> p; }
class N1 implements Serializable { transient Plain a; static Plain b; final Plain c = null; volatile Plain d; private Plain e, f; public Plain g; FileInputStream h; Thread i; Runnable j; Function<String, String> k; Comparator<String> l; Collection<String> m; Set<String> n; SortedMap<String, String> o; Optional<String> p; Iterator<String> q; }
class N2 implements Serializable { Plain a; private void writeObject(ObjectOutputStream o) { } }
class N3 implements Serializable { Plain a; private void readObject(ObjectInputStream o) { } }
class N4 implements Serializable { Plain a; private Object writeReplace() { return null; } }
class N5 implements Serializable { Plain a; private Object readResolve() { return null; } }
class N6 implements Externalizable { Plain a; public void writeExternal(ObjectOutput o) { } public void readExternal(ObjectInput o) { } }
class N7 extends Ser { Plain a; }
class N8 extends Exception { Plain a; }
enum N9 { A; Plain a; }
record P1(Plain a) implements Serializable { }
class P2<T, U extends Serializable, V extends Plain> implements Serializable { T a; U b; V c; List<T> d; T[] e; }
class P3 implements Serializable { static final long serialVersionUID = 1L; Object o; Object[] p; Object[][] q; Number r; CharSequence s; Class<?> t; Locale u; Date v; Charset w; java.nio.charset.Charset x; java.net.URL y; java.util.regex.Pattern z; }
class P4 implements Serializable { class In { Plain a; } class In2 implements Serializable { Plain a; } Object o = new Serializable() { Plain b; }; Object p = new Ser() { Plain b; }; }
class P5 extends Plain { Plain a; }
class P6 implements Serializable { StringBuilder a; Enum<?> b; N9 c; P1 d; Lock e; java.util.concurrent.locks.Lock f; java.util.concurrent.locks.ReentrantLock g; java.util.concurrent.atomic.AtomicInteger h; Logger i; java.util.logging.Logger j; InputStream k; ThreadLocal<String> l; java.lang.reflect.Method m; Exception n; Annotation o; }
interface Pi extends Serializable { Plain A = null; }
class P7 implements Pi { Plain a; }
class P8 extends Unknown implements Serializable { Plain a; }
class P9 extends javax.swing.JPanel { Plain a; }
class Q1 implements Serializable { Plain a; void writeObject() { } }
class Q2 implements Serializable { Plain a; void writeObject(ObjectOutputStream o, int b) { } public Object writeReplace(int x) { return null; } }
class Q3 implements Serializable { List<Plain> a1; List a2; ArrayList<Plain> a3; Map.Entry<String, String> a4; Iterable<String> a5; Queue<String> a6; Deque<String> a7; List<String>[] a8; Collection a9; NavigableSet<String> b1; Properties b2; AbstractList<String> b3; AbstractMap<String, String> b4; EnumMap<N9, String> b5; BitSet b6; Random b7; Scanner b8; Timer b9; }
