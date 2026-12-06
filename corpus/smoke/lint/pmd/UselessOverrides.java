package com.example.smoke.lint.pmd;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

class Base {
  protected void prot() {}
  void pack() {}
  public int value(int a, int b) { return a + b; }
  public void doIt() throws IOException {}
  protected Object make() { return null; }
  public String name(String s) { return s; }
}

class Overrides extends Base {
  @Override
  protected void prot() {
    super.prot();
  }

  @Override
  public void pack() {
    super.pack();
  }

  @Override
  public int value(int a, int b) {
    return super.value(a, b);
  }

  @Override
  public void doIt() throws IOException {
    super.doIt();
  }

  @Override
  public Object make() {
    return super.make();
  }

  public String name(String s) {
    return super.name(s);
  }

  @Override
  public String toString() {
    return super.toString();
  }

  @Override
  public int hashCode() {
    return super.hashCode();
  }

  @Override
  public boolean equals(Object o) {
    return super.equals(o);
  }

  @Override
  protected Object clone() throws CloneNotSupportedException {
    return super.clone();
  }

  @Override
  protected void finalize() throws Throwable {
    super.finalize();
  }
}

class Swapped extends Base {
  @Override
  public int value(int a, int b) {
    return super.value(b, a);
  }

  @Override
  public String name(String s) {
    return super.name(s.trim());
  }

  @Override
  public void doIt() throws IOException {
    super.doIt();
    super.doIt();
  }

  @Override
  public Object make() {
    return (Object) super.make();
  }

  @Override
  protected void prot() {
    this.pack();
  }
}

class Annotated extends Base {
  @Deprecated
  @Override
  public int value(int a, int b) {
    return super.value(a, b);
  }

  @Override
  public final String name(String s) {
    return super.name(s);
  }

  @Override
  public synchronized void doIt() throws IOException {
    super.doIt();
  }

  /** Documented. */
  @Override
  protected void prot() {
    super.prot();
  }

  @Override
  public Object make() {
    // A comment.
    return super.make();
  }
}

class Widening extends ArrayList<String> {
  @Override
  public Object clone() {
    return super.clone();
  }

  @Override
  public boolean add(String s) {
    return super.add(s);
  }

  @Override
  public int size() {
    return (super.size());
  }

  @Override
  public String get(final int i) {
    return super.get(i);
  }

  @Override
  public boolean isEmpty() {
    return super.contains(null);
  }

  @Override
  protected void removeRange(int a, int b) {
    super.removeRange(a, b);
  }
}

class Cloner implements Cloneable {
  @Override
  public Object clone() throws CloneNotSupportedException {
    return super.clone();
  }
}

class Cloner2 implements Cloneable {
  @Override
  protected Object clone() throws CloneNotSupportedException {
    return super.clone();
  }

  @Override
  public String toString() {
    return super.toString();
  }
}

class Ctor extends Base {
  Ctor() {
    super();
  }

  void own(int a) {
    super.pack();
  }

  static <T> List<T> of() {
    return new ArrayList<T>() {
      @Override
      public boolean add(T t) {
        return super.add(t);
      }
    };
  }
}

interface Shape {
  default int sides() { return 0; }
}

class Square implements Shape {
  @Override
  public int sides() {
    return Shape.super.sides();
  }
}

class Varargs extends Base {
  public int value(int... a) {
    return super.value(a[0], a[1]);
  }

  @Override
  public String name(String t) {
    return super.name(t);
  }

  @Override
  public void pack() {
    super.pack();
    ;
  }

  @Override
  public void doIt() throws IOException, RuntimeException {
    super.doIt();
  }
}
