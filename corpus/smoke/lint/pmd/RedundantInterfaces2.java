package a;
import java.util.*;
import java.io.*;
import org.x.Other;
interface I { }
interface J extends I { }
enum H1 implements I, J { A }
enum H3 implements J, I { A; }
enum H4 implements Comparable<H4> { A }
interface S extends Serializable { }
class S1 implements S, Serializable { }
interface S2 extends S, Serializable { }
class S3 extends S1 implements Serializable { }
interface U extends Unknown { }
class U1 implements U, Unknown { }
class U2 extends U1 implements U, Unknown { }
interface O extends Other { }
class O1 implements O, Other { }
class O2 extends O1 implements Other { }
class O3 implements Other, Other { }
class Z<T> implements List<T> { }
class Z1 extends Z<String> implements List<String> { }
class Z2 extends Z<String> implements List<Object> { }
class Z3 extends Z<String> implements List { }
class Z4 extends Z implements List<String> { }
class Z5 extends Z implements List { }
class Z6<T> extends Z<T> implements List<T> { }
class Z7<T> extends Z<T> implements Collection<T>, @A Iterable<T> { }
class Z8 extends Z<Unknown> implements List<Unknown> { }
class Z9 extends Z<Other> implements List<Other> { }
class Q1 extends AbstractMap<String, List<String>> implements Map<String, List<String>>, Cloneable { }
class Q2 extends java.util.ArrayList<String> implements Runnable { class I2 extends Q2 implements List<String> { } }
class Q3 extends Q2 implements Runnable, List<String> { }
abstract class Q4 implements Comparator<String>, java.util.function.Function<String, String> { }
class Q5 extends InputStream implements Closeable, AutoCloseable { }
interface Q6 extends Closeable, AutoCloseable { }
class Q7 { void m() { class L extends Q5 implements Closeable { } } }
interface Q9<T extends Q9<T>> extends Comparable<T> { }
class R1 implements Q9<R1>, Comparable<R1> { }
class R2<T> implements Comparable<R2<T>>, Q9 { }
sealed interface R4 extends I permits R5 { }
non-sealed class R5 implements R4, I { }
@FunctionalInterface interface R6 extends I, Runnable { }
