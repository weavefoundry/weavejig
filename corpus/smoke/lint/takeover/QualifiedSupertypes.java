package com.example.smoke.lint.takeover;

import java.util.HashMap;
import java.util.TreeSet;

class QualifiedSupertypeA extends java.util.HashMap<String, String> { }
class QualifiedSupertypeB extends java.util.HashMap { }
class QualifiedSupertypeC extends HashMap<String, String> { }
class QualifiedSupertypeD extends HashMap { }
class QualifiedSupertypeE implements java.io.Serializable, Comparable<java.util.HashMap<String, String>> { }
class QualifiedSupertypeF extends java.util.TreeSet<java.util.HashSet<String>> { }
class QualifiedSupertypeG extends TreeSet<java.util.HashSet<String>> { }
class QualifiedSupertypeH<T extends java.util.HashMap<String, String>> { }
class QualifiedSupertypeI<T extends java.util.HashMap> { }
class QualifiedSupertypeJ {
  java.util.HashMap<String, String> a;
  java.util.HashMap b;
  java.util.List<java.util.HashMap<String, String>> c;
  java.util.List<java.util.HashMap> d;
  Object e = new Object() { java.util.HashMap<String, String> f; };
  interface K extends java.util.Map<java.util.HashMap, java.util.HashMap<String, String>> { }
  record L(int x) implements Comparable<java.util.TreeSet<String>> { public int compareTo(java.util.TreeSet<String> o) { return 0; } }
  enum M implements Comparable2<java.util.TreeSet> { }
}
