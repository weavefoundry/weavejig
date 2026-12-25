package a;
import java.util.*;
import java.io.*;
interface I { }
interface J extends I { }
class A implements I, J { }
class C extends A implements J { }
class D implements J, I { }
class E1 implements J, java.io.Serializable { }
class F1 extends ArrayList<String> implements List<String> { }
class F2 extends ArrayList<String> implements List, RandomAccess, Serializable, Cloneable { }
interface G1 extends List<String>, Collection<String> { }
interface G2 extends Collection<String>, List<String>, Iterable<String> { }
enum H1 implements Comparable<H1>, Serializable, I { }
record H2(int a) implements I, J { }
class K1 extends Unknown implements I { }
class K2 extends K1 implements I { }
class K3<T> implements Comparable<K3<T>> { }
class K4 extends K3<String> implements Comparable<K4> { }
class K5 { Object o = new J() { }; class K6 implements I, J { } }
abstract class K7 extends AbstractList<String> implements List<String>, Iterable<Object> { }
class K8 implements I, I { }
class K9 extends Thread implements Runnable { }
class L1 extends Exception implements Serializable { }
class L2 implements Unknown, Unknown { }
class L3 implements java.util.List<String>, Collection<String>, Iterable<String> { }
interface L4 extends I, J { }
class L5 extends C implements I { }
interface L6 extends I, Unknown2, L4 { }
class L7 extends java.util.HashMap<String, String> implements Map<String, String> { }
