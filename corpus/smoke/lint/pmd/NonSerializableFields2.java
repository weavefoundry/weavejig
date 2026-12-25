package a;
import java.io.*;
import java.util.*;
import java.util.function.*;
import java.util.concurrent.atomic.*;
interface I { }
class Plain { }
abstract class Abs { }
class Gen<T> { }
class SGen<T> implements Serializable { }
class A1 implements Serializable { Abs a; List<Object> b; List<I> c; List<Runnable> d; List<List<Plain>> e; Optional<Plain> f; Function<Plain, String> g; Map.Entry<String, Plain> h; AtomicReference<Plain> i; List<? extends Plain> j; List<Plain[]> k; Collection<Plain> l; Comparator<Plain> m; Class<Plain> n; Gen<String> o; SGen<Plain> p; Gen<Plain> q; List<Abs> r; List<InputStream> s; Iterable<Plain> t; Set<Plain> u; Queue<Plain> v; Map<Plain, String> w; List<? super Plain> x; List<?> y; Supplier<Plain> z; }
class A2 implements Serializable { Plain a; private void writeObject(ObjectOutputStream o) { } private void readObject(ObjectInputStream o) { } }
class A3 implements Serializable { Plain a; private Object writeReplace() { return null; } private Object readResolve() { return null; } }
class A4 implements Serializable { Plain a; private void writeObject(ObjectOutputStream o) { } private Object readResolve() { return null; } }
class A5 implements Serializable { Plain a; void writeObject(ObjectOutputStream o) { } void readObject(ObjectInputStream o) { } }
class A6 implements Serializable { Plain a; public Object writeReplace() { return null; } public Object readResolve() { return null; } }
class A7 implements Serializable { Plain a; private void writeObject() { } private void readObject() { } }
class A8 extends A2 { Plain b; }
class A9 implements Serializable { Plain a; private void writeObject(ObjectOutputStream o) { } private Object writeReplace() { return null; } }
class B1 implements Serializable { Plain a; private void readObject(ObjectInputStream o) { } private Object readResolve() { return null; } }
class B2 implements Serializable { Plain a; private void readObject(ObjectInputStream o) { } private Object writeReplace() { return null; } }
class B3<T extends Plain> implements Serializable { List<T> a; T b; Map<String, T> c; Gen<T> d; }
class B4 implements Serializable { List<Optional<String>> a; List<Thread> b; ArrayList<Gen<String>> c; ArrayList<Object> d; Map<String, List<Plain>> e; Object f; Unknown<Plain> g; Gen<Unknown> h; Unknown[] i; List<Unknown> j; Vector<Plain> k; LinkedList<Plain> l; EnumMap<TT, Plain> m; enum TT { A } TT n; }
class B5 implements Serializable { InputStream a; Reader b; Number c; Calendar d; AbstractList<String> e; ClassLoader f; TimeZone g; java.text.Format h; java.text.DateFormat i; Process j; Writer k; FilterInputStream l; java.util.concurrent.ExecutorService m; java.nio.ByteBuffer n; java.nio.file.Path o; java.security.MessageDigest p; Void q; }
class B6 implements Comparator<String>, Serializable { Plain a, b = new Plain(); Plain c[]; Gen<String>[] d; public final transient Plain e = null; }
class B7 extends ArrayList<String> { Plain a; class C { Plain b; } static class D { Plain b; } }
@SuppressWarnings("serial") class B8 implements Serializable { Plain a; }
class B9 { class Loc { void m() { class Lx implements Serializable { Plain a; } Object o = new ArrayList<String>() {{ add("a"); }}; Object q = new ArrayList<String>() { Plain b; }; } } }
class C1 implements Serializable { static class Holder { Plain a; } private final Holder h = new Holder(); private final Optional<String> s = null; private final Object lock = new Object(); }
