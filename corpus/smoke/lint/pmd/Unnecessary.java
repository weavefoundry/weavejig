package pmd;

import java.util.ArrayList;
import java.util.List;

/** Probes for the rules about code that says nothing. */
@SuppressWarnings(value = "unchecked")
public class Unnecessary extends ArrayList<String> {

  /** A dangling comment before another. */
  /** The real comment. */
  int field;

  @SuppressWarnings(value = {"a", "b"})
  int arrayValue;

  @SuppressWarnings("fine")
  int plain;

  @Deprecated(since = "1")
  int otherElement;

  @Deprecated(since = "1", forRemoval = true)
  int twoElements;

  @java.lang.SuppressWarnings(value = "qualified")
  int qualified;

  @Override
  public int size() {
    return super.size();
  }

  @Override
  public void clear() {
    super.clear();
  }

  @Override
  public boolean add(String e) {
    return super.add(e);
  }

  @Override
  public void add(int index, String e) {
    super.add(index, e);
  }

  @Override
  public String set(int index, String e) {
    return super.set(index, e + "x");
  }

  @Override
  public String remove(int index) {
    return super.get(index);
  }

  @Override
  public boolean addAll(java.util.Collection<? extends String> c) {
    System.out.println();
    return super.addAll(c);
  }

  @Override
  public String get(int index) {
    return (super.get(index));
  }

  @Override
  @Deprecated
  public boolean isEmpty() {
    return super.isEmpty();
  }

  @Override
  public synchronized int hashCode() {
    return super.hashCode();
  }

  @Override
  public final String toString() {
    return super.toString();
  }

  @Override
  public Object clone() {
    return super.clone();
  }

  @Override
  protected void removeRange(int from, int to) {
    super.removeRange(to, from);
  }

  @Override
  public boolean contains(Object o) {
    return this.contains(o);
  }

  @Override
  public int indexOf(Object o) {
    return super.indexOf(null);
  }

  public boolean equals(Object o) {
    return super.equals(o);
  }

  @Override
  protected void finalize() throws Throwable {
    super.finalize();
  }

  @Override
  public List<String> subList(int a, int b) {
    /** A dangling comment in a body. */
    return super.subList(a, b);
  }

  Unnecessary() {
    super();
  }

  Unnecessary self() {
    Unnecessary a = Unnecessary.this;
    Runnable r =
        new Runnable() {
          @Override
          public void run() {
            System.out.println(Unnecessary.this);
          }
        };
    Runnable l = () -> System.out.println(Unnecessary.this.field);
    return Unnecessary.this;
  }

  class Inner {
    Unnecessary outer = Unnecessary.this;
    Inner self = Inner.this;
    int f = Inner.this.hashCode();
  }

  enum E {
    A {
      @Override
      E self() {
        return E.this;
      }
    };

    E self() {
      return E.this;
    }
  }

  /** Documents an initializer. */
  static {
    System.out.println();
  }

  /** Documents a constructor. */
  Unnecessary(int a) {}

  /** Documents an enum. */
  enum Documented {
    /** Documents a constant. */
    A
  }

  /** Before an annotation. */
  @Deprecated
  /** After an annotation. */
  int annotated;

  /* A block comment is fine. */
  /** Dangles at the end of the class. */
}
/** Dangles at the end of the file. */
