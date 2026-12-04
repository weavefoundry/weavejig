package com.example.smoke.lint.checks;

import java.util.*;
import java.util.HashMap;

public class Types {
  Boolean a = new Boolean(true);
  Object b = new java.lang.Boolean(false);
  Object c = new Integer(1);
  Object d = new ArrayList<String>();
  Object e = new java.util.ArrayList<>();
  Object f = new Types.Inner();
  Object g = new Inner();
  Object h = new Boolean[1];
  Object i = new HashMap<String, String>() {};
  Object j = Boolean.valueOf(true);
  Object k = new n.Types();
  Object l = new Thread();
  Object m = new String("x");
  static class Inner {}
  static class Boolean2 {}
  class String2 { Object s = new String("y"); }

  HashSet<String> t1;
  java.util.HashSet<String> t2;
  private TreeSet<String> t3;
  public LinkedHashMap<String, String> t4;
  HashMap<String, List<TreeMap<String, String>>> t5;
  Set<String> t6 = new HashSet<>();
  TreeMap<?, ?>[] t7;
  List<? extends HashSet<String>> t8;
  public HashSet<String> m1(TreeSet<String> p, final LinkedHashSet<String> q) throws RuntimeException {
    HashMap<String, String> local = null;
    Object o = (TreeMap<String, String>) null;
    for (HashSet<String> x : new ArrayList<HashSet<String>>()) {}
    try (AbstractTypeResource r = null) {} catch (Exception e) {}
    if (o instanceof HashSet) {}
    if (o instanceof LinkedHashMap<?, ?> lhm) {}
    Class<?> cl = HashSet.class;
    Runnable r = () -> { TreeSet<String> ts; };
    java.util.function.Function<HashSet<String>, TreeSet<String>> fn = null;
    return null;
  }
  private HashSet<String> m2() { return null; }
  protected TreeMap<String, String> m3() { return null; }
  @Override public HashSet<String> clone() { return null; }
  @Deprecated public HashSet<String> dep() { return null; }
  static <T extends HashSet<String>> void gen(T t) {}
  AbstractFoo abs1; FooAbstract abs2; AbstractList<String> abs3;
  interface I { HashSet<String> im(); TreeSet<String> F = null; }
  record R(HashSet<String> rc) {}
  enum E { A; HashMap<String, String> ef; }
  class Ext extends HashMap<String, String> implements Comparable<TreeSet<String>> { public int compareTo(TreeSet<String> o) { return 0; } }
  @interface An { Class<? extends HashSet> v(); }
  HashMap.Entry<String, String> entry;
  Map.Entry<String, HashSet<String>> entry2;
  Types(HashSet<String> ctor) {}
  void arr(HashSet<String>[] a, TreeSet<String>... b) {}
  Object v() { var x = new HashSet<String>(); return null; }
}
class AbstractTypeResource implements AutoCloseable { public void close() {} }
class AbstractFoo {} class FooAbstract {}
