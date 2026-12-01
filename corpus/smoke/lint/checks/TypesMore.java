package com.example.smoke.lint.checks;

import java.util.HashSet;
import java.util.function.*;
import x.y.Custom;
import x.z.*;

public class TypesMore {
  void m() {
    try (HashSetResource r = null; java.util.TreeSet<String> ts = null) {} catch (HashSetException | RuntimeException e) {}
    BiFunction<Object, Object, Object> f = (HashSet<String> a, java.util.TreeMap<String, String> b) -> null;
    for (HashSet<String> i = null, j = null; ; ) {}
    HashSet<String>[] arr = null;
    final java.util.HashSet<String> q = null;
    Custom c1; x.y.Custom c2; Starred s1; x.z.Starred s2; Other o1;
    Object o = new Object() { HashSet<String> anonField; HashSet<String> anonMethod() { return null; } };
    class Local { HashSet<String> lf; }
  }
  @java.lang.Override public HashSet<String> q1() { return null; }
  public HashSet<String> getEnvironment() { return null; }
  public HashSet<String> getInitialContext(HashSet<String> p) { return null; }
  public void setEnvironment(HashSet<String> p) {}
  public HashSet<String> pub; protected HashSet<String> prot; HashSet<String> pkg; private HashSet<String> priv; static HashSet<String> stat; final HashSet<String> fin = null;
  public HashSet<String> pubM() { return null; } private HashSet<String> privM() { return null; }
  AbstractList1 a1; n.AbstractList1 a2; AbstractOk a3; MyAbstract a4; Abstract a5; abstractLower a6;
  AbstractList1 am(AbstractList1 p) { AbstractList1 l; return null; }
  <T extends HashSet<String> & Comparable<T>> T bounded() { return null; }
  class G<T extends HashSet<String>> {}
  interface J extends Comparable<HashSet<String>> {}
  enum En implements Comparable2<HashSet<String>> { A }
  record Rec<T extends HashSet<String>>(T t) implements Comparable2<HashSet<String>> {}
  HashSet<String> @Deprecated [] annArr;
  @Deprecated HashSet<String> annotated;
  TypesMore() throws HashSetException {}
  void thr() throws HashSetException {}
  Object cast = (HashSet<String>) null;
  Supplier<HashSet<String>> sup = HashSet<String>::new;
  HashSet raw;
}
class HashSetResource implements AutoCloseable { public void close() {} }
class HashSetException extends RuntimeException {}
class AbstractList1 {} class AbstractOk {} class MyAbstract {} class Abstract {} class abstractLower {}
interface Comparable2<T> {}
