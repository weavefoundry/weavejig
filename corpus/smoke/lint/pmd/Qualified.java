package com.example.smoke.lint.pmd;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import q.Unresolved;
import q.Helper;
import static java.util.Collections.emptyList;
import static java.util.Objects.*;
import static q.Helper.help;
import static q.Helper.CONSTANT;
import static q.Wild.*;

class Qualified {
  static final int LIMIT = 1;
  static int counter;
  int instance;

  static void util() {}
  static void util(int a) {}
  void member() {}

  interface Inner {}
  enum Color { RED, GREEN; Color other() { return Color.RED; } }

  java.util.List<String> a;
  java.util.Set<String> b;
  java.lang.String c;
  java.lang.Object d = new java.util.ArrayList<java.lang.Integer>();
  Map.Entry<String, String> e;
  java.util.Map.Entry<String, String> f;
  com.example.smoke.lint.pmd.Qualified g;
  com.example.smoke.lint.pmd.Other h;
  Qualified.Inner i;
  com.example.smoke.lint.pmd.Qualified.Inner j;
  q.Unresolved k;
  java.util.concurrent.atomic.AtomicInteger l;
  java.lang.reflect.Method m;
  java.util.Collections n;

  void run(int LIMIT2, List<String> list) throws java.io.IOException, java.lang.Exception {
    int x = Qualified.LIMIT;
    Qualified.counter++;
    Qualified.util();
    Qualified.util(1);
    com.example.smoke.lint.pmd.Qualified.util();
    this.member();
    Qualified.this.member();
    Collections.emptyList();
    Collections.emptySet();
    java.util.Collections.emptyList();
    java.util.Objects.requireNonNull(list);
    java.util.Objects.hash(1);
    Helper.help();
    Helper.other();
    Wild.anything();
    int y = Helper.CONSTANT + Helper.OTHER + Integer.MAX_VALUE + java.lang.Integer.MIN_VALUE;
    Color col = Color.RED;
    Qualified.Color col2 = Qualified.Color.GREEN;
    Object o = (java.util.List<?>) list;
    boolean t = o instanceof java.util.List;
    java.util.function.Function<String, String> fn = java.lang.String::trim;
    Runnable r = Qualified::util;
    Class<?> cls = java.util.List.class;
    Math.max(1, 2);
    java.lang.Math.max(1, 2);
    System.out.println(java.lang.Integer.valueOf(1));
  }

  void shadow(int counter, int LIMIT) {
    int a = Qualified.LIMIT;
    Qualified.counter = 1;
    String util = "";
    Qualified.util();
  }

  static class Nested {
    int LIMIT;
    void util(String s) {}
    void run() {
      int a = Qualified.LIMIT;
      int b = Qualified.counter;
      Qualified.util();
      Qualified.Inner in = null;
      Nested.go();
      Qualified.Nested.go();
    }
    static void go() {}
  }

  class Deep {
    void run() {
      Qualified.util();
      int a = Qualified.LIMIT + Qualified.counter;
      Runnable r = new Runnable() {
        public void run() {
          Qualified.util();
          int b = Qualified.LIMIT;
        }
        void util() {}
      };
      Runnable s = () -> Qualified.util();
    }
  }

  static int early = Qualified.late;
  static int late = 1;

  @SuppressWarnings(Qualified.NAME)
  static final String NAME = "x";
}

class Second extends Qualified {
  void run() {
    Qualified.util();
    int a = Qualified.LIMIT;
    Second.util();
    Qualified.Inner in = null;
    Second.Inner in2 = null;
  }
}
