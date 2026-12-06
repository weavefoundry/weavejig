package com.example.smoke.lint.pmd;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import q.Unknown;

class Base2 {
  protected void prot() {}
  void pack() {}
  void pack2() {}
  void pack3() {}
  private void priv() {}
  public int value(int a, int b) { return a + b; }
  public void doIt() throws IOException {}
  protected Object make() { return null; }
  public String name(String s) { return s; }
  public String name(String s, int i) { return s; }
  public <T> T pick(T t) { return t; }
  public static void stat() {}
  public void many(int... a) {}
  public void arr(int[] a) {}
}

class A1 extends Base2 {
  @Override
  public void pack() {
    super.pack();
  }

  @Override
  void pack2() {
    super.pack2();
    ;
  }

  @Override
  protected void pack3() {
    super.pack3();
  }

  public void priv() {
    super.pack();
  }

  @Override
  public String name(String s) {
    return super.name(s, 1);
  }

  @Override
  public String name(String s, int i) {
    return super.name(s);
  }

  @Override
  public <T> T pick(T t) {
    return super.pick(t);
  }

  @Override
  public void many(int... a) {
    super.many(a);
  }

  @Override
  public void arr(int[] a) {
    super.arr(a);
  }

  @Override
  public Object make() {
    // A comment.
    return super.make();
  }

  @Override
  public strictfp int value(int a, int b) {
    return super.value(a, b);
  }

  @Override
  public void doIt() {
    try {
      super.doIt();
    } catch (IOException e) {
    }
  }
}

class A2 extends Base2 {
  @Override
  public int value(int a, int b) {
    // A comment.
    return super.value(a, b);
  }

  @Override
  public void doIt() throws IOException {
    { super.doIt(); }
  }

  @Override
  @SuppressWarnings("x")
  public String name(String s) {
    return super.name(s);
  }

  @Override
  public String name(final String s, final int i) {
    return super.name((s), i);
  }

  @Override
  public <T> T pick(T t) {
    return super.<T>pick(t);
  }

  @Override
  public void many(int... a) {
    this.many(a);
  }

  @Override
  public void arr(int[] a) {
    A2.super.arr(a);
  }
}

class U extends Unknown {
  @Override
  public void foo() {
    super.foo();
  }

  @Override
  protected int bar(int a) {
    return super.bar(a);
  }

  @Override
  public Object clone() {
    return super.clone();
  }

  public void baz(String a, List<String> b) {
    super.baz(a, b);
  }

  @Override
  protected void finalize() throws Throwable {
    super.finalize();
  }

  @Override
  public String toString() {
    return super.toString();
  }

  @Override
  public final int hashCode() {
    return super.hashCode();
  }

  @Override
  public synchronized boolean equals(Object o) {
    return super.equals(o);
  }

  @Override
  public void qux(int a) {
    super.qux(a + 0);
  }

  @Override
  public void lit() {
    super.lit(1);
  }

  @Override
  public int field(int a) {
    return super.field;
  }

  @Override
  public int chained(int a) {
    return super.chained(a).length;
  }

  @Override
  public void other(int a) {
    super.another(a);
  }
}

abstract class Abs {
  @Override
  public abstract String toString();

  @Override
  protected Object clone() throws CloneNotSupportedException {
    return super.clone();
  }

  @Override
  public int hashCode() {
    return super.hashCode();
  }
}

enum E {
  ONE {
    @Override
    public String toString() {
      return super.toString();
    }
  };

  @Override
  public String toString() {
    return super.toString();
  }
}

record R(int a) {
  @Override
  public String toString() {
    return super.toString();
  }

  @Override
  public int hashCode() {
    return super.hashCode();
  }
}

interface I2 extends List<String> {
  @Override
  default boolean add(String s) {
    return List.super.add(s);
  }
}

class Th extends Thread {
  @Override
  public void run() {
    super.run();
  }

  @Override
  public synchronized void start() {
    super.start();
  }

  @Override
  protected Object clone() throws CloneNotSupportedException {
    return super.clone();
  }
}

class Ex extends Exception {
  @Override
  public String getMessage() {
    return super.getMessage();
  }

  @Override
  public synchronized Throwable getCause() {
    return super.getCause();
  }

  @Override
  public synchronized Throwable fillInStackTrace() {
    return super.fillInStackTrace();
  }
}
