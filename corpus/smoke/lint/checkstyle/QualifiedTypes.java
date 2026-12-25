package com.example.smoke.lint.checkstyle;
import java.util.Map;
import java.util.*;
import java.util.concurrent.TimeUnit;
import static java.util.Objects.requireNonNull;
import java.awt.*;
import foo.Bar;
@java.lang.Deprecated
public class QualifiedTypes extends java.util.ArrayList implements java.util.List<java.lang.String>, java.io.Serializable {
  java.util.Map a;
  java.util.Map.Entry b;
  java.util.List c;
  java.util.Date d;
  java.sql.Date e;
  foo.Baz f;
  foo.Bar g;
  baz.Bar h;
  p.QualifiedTypes i;
  java.lang.String j;
  java.util.concurrent.ConcurrentMap<java.util.Set, foo.Bax> k;
  java.util.Set[] l;
  Map.Entry m;
  java.io.File n; File n1;
  java.nio.file.Path q;
  x.Integer r; Integer r1;
  x.Long s;
  java.util.function.Function<String, String> t = java.util.function.Function.identity();
  java.util.Vector u = new java.util.Vector();
  java.util.Stack v = (java.util.Stack) u;
  Object w = java.util.BitSet.class;
  Object x = java.util.Locale::toString;
  Object y = java.util.Locale::new;
  Object y1 = java.util.Locale[]::new;
  boolean z = u instanceof java.util.LinkedList;
  boolean z1 = u instanceof java.util.LinkedList zz;
  <T extends java.util.Queue & java.util.Deque> void m(java.util.TreeMap aa, java.util.TreeSet... bb) throws java.io.IOException, java.sql.SQLException {
    java.util.Random local = java.util.Random.foo();
    for (java.util.UUID id : ids) { }
    try { } catch (java.net.URISyntaxException | java.net.MalformedURLException ex) { }
    try (java.io.Reader rd = null) { }
    int[] arr = new java.util.Currency[1];
    java.util.List.of();
    new java.util.Timer() { };
    @java.lang.SuppressWarnings("x") int qq;
    java.util.Scanner ann;
    java.util.@A Scanner ann2;
    List<? extends java.util.Formatter> wild;
    List<? super java.util.Formatter> wild2;
  }
  java.util.Objects ob;
  static class Inner { } 
  foo.Inner in; Inner in2;
  foo.Inner2 in3;
  x.y.Z zz1; x.y.Z zz2; x.w.Z zz3;
  x.Color col; Color col2;
  x.Robot rob;
  a.B.C abc;
  a.b.c dd;
  java.util.Map.Entry<java.util.Calendar, String> ee;
}
