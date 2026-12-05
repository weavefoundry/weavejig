package probe.pmd;

import java.util.ArrayList;
import java.util.List;

/** Probes for the PMD rules about how a class is put together. */
public class ClassDesign extends ArrayList<String> {

  private static final long serialVersionUID = 1L;

  // --- CallSuperInConstructor ---

  public ClassDesign() {
    add("no call");
  }

  public ClassDesign(int capacity) {
    super(capacity);
  }

  public ClassDesign(String first) {
    this();
    add(first);
  }

  public ClassDesign(List<String> all) {
    // A comment is not a call.
  }

  static class NoSuperclass {
    NoSuperclass() {}
  }

  static class Inner extends NoSuperclass {
    Inner() {}

    <T> Inner(T value) {
      value.toString();
    }

    Inner(int a, int b) {
      super
          ();
    }
  }

  enum Color {
    RED;

    Color() {}
  }

  interface Shape {}

  static class Circle implements Shape {
    Circle() {}
  }

  record Point(int x, int y) {
    Point {}
  }

  // --- AvoidFieldNameMatchingMethodName ---

  static class Names {
    int size;
    String toString;
    int COUNT;
    @Deprecated
    int first, second;
    int unrelated;

    int size() {
      return size;
    }

    public String ToString() {
      return toString;
    }

    int count() {
      return COUNT;
    }

    void second() {}

    static class Nested {
      int unrelated;

      void outer() {}
    }

    void unrelated(int overloaded) {}
  }

  interface Constants {
    int LIMIT = 1;

    int limit();
  }

  enum Level {
    LOW;

    int rank;

    int rank() {
      return rank;
    }

    void low() {}
  }

  // --- AvoidSynchronizedStatement, AvoidSynchronizedAtMethodLevel ---

  private final Object lock = new Object();

  synchronized void whole() {}

  static synchronized void wholeStatic() {}

  @Deprecated
  public
  synchronized
  void spread() {}

  void part() {
    synchronized (lock) {
      synchronized (this) {
        add("x");
      }
    }
    Runnable r =
        () -> {
          synchronized (ClassDesign.class) {
            add("y");
          }
        };
    r.run();
  }

  // --- AvoidUsingVolatile ---

  private volatile int counter;

  @Deprecated
  private
  volatile
  boolean flag, other;

  private transient int plain;
}
