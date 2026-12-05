package pmd;

import static java.util.Collections.emptyList;
import static java.util.Collections.emptyMap;
import static java.util.concurrent.TimeUnit.*;
import static java.lang.Math.PI;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import java.util.function.*;

/** Probes for the rule about names that are qualified without need. */
public class UnnecessaryQualifiers extends Thread implements Serializable {

  static final int CONSTANT = 1;
  static int counter;
  int instance;

  java.util.List<String> importedType;
  java.util.ArrayList<String> importedType2 = new java.util.ArrayList<>();
  java.util.Set<String> notImported;
  java.util.function.Function<String, String> onDemand;
  java.lang.String javaLang;
  java.lang.Object javaLang2 = new java.lang.Object();
  java.util.Map.Entry<String, String> nested;
  Map.Entry<String, String> fine;
  pmd.UnnecessaryQualifiers samePackage;
  pmd.Other samePackageOther;
  UnnecessaryQualifiers.Inner ownInner;
  UnnecessaryQualifiers.Inner.Deep ownDeep;
  Inner.Deep okDeep;
  java.util.Date[] array;
  List<java.util.List<java.lang.String>> generic;

  static int helper() {
    return 1;
  }

  static int shadowedHelper() {
    return 1;
  }

  void statics(int emptyMap) {
    Object a = Collections.emptyList();
    Object b = emptyList();
    Object c = Collections.emptyMap();
    Object d = Collections.emptySet();
    Object e = java.util.Collections.emptyList();
    Object f = TimeUnit.SECONDS;
    Object g = TimeUnit.valueOf("SECONDS");
    Object h = Math.PI;
    Object i = Math.E;
    Object j = Math.abs(1);
    int k = UnnecessaryQualifiers.CONSTANT + UnnecessaryQualifiers.counter + UnnecessaryQualifiers.helper();
    int l = CONSTANT + counter + helper();
    Thread m = Thread.currentThread();
    Object n = Thread.State.NEW;
    int o = Thread.MAX_PRIORITY;
    Object p = UnnecessaryQualifiers.class;
    Object q = java.util.List.class;
    Supplier<Object> r = Collections::emptyList;
    Supplier<Object> s = UnnecessaryQualifiers::helper;
    int counter = 2;
    int t = UnnecessaryQualifiers.counter;
    UnnecessaryQualifiers.counter = 3;
    Object u = Inner.INNER_CONSTANT;
    Object v = UnnecessaryQualifiers.Inner.INNER_CONSTANT;
    this.instance = 1;
    Object w = Color.RED;
  }

  static class Inner {
    static final int INNER_CONSTANT = 1;

    static int shadowedHelper() {
      return 2;
    }

    static class Deep {}

    int use() {
      return UnnecessaryQualifiers.helper()
          + UnnecessaryQualifiers.shadowedHelper()
          + UnnecessaryQualifiers.CONSTANT
          + Inner.INNER_CONSTANT
          + Inner.shadowedHelper()
          + Thread.MIN_PRIORITY;
    }

    UnnecessaryQualifiers outer = new UnnecessaryQualifiers();
    Inner self = new UnnecessaryQualifiers.Inner();
  }

  enum Color {
    RED,
    GREEN;

    Color other() {
      return this == Color.RED ? Color.GREEN : Color.valueOf("RED");
    }
  }

  Object anonymous() {
    return new ArrayList<String>() {
      {
        Object x = ArrayList.class;
        Object y = Collections.emptyList();
      }
    };
  }

  /** {@link java.util.List} in a comment is fine. */
  @java.lang.Deprecated
  @java.lang.SuppressWarnings("x")
  void annotations() throws java.io.IOException, java.lang.Exception {}
}

class Other {}
