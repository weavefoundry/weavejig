package com.example.smoke.lint.javadoc;

import java.io.IOException;

/** The tags of a method's comment against its signature. */
public class MethodTags {
  /** No tags at all. */
  public int noTags(int a, String b) throws IOException {
    return 1;
  }

  /**
   * Too many.
   *
   * @param a the a
   * @param c not a parameter
   * @param a again
   * @return the result
   * @return again
   * @throws IOException never
   */
  public int extra(int a, String b) {
    return 1;
  }

  /**
   * Tags that say nothing.
   *
   * @param a
   * @return
   */
  public int emptyDescriptions(int a) {
    return 1;
  }

  /**
   * Described on the next line.
   *
   * @param a
   *     the a
   * @return
   *     the result
   */
  public int nextLine(int a) {
    return 1;
  }

  /**
   * Returns nothing.
   *
   * @return something
   */
  public void voidReturns() {}

  /**
   * Returns nothing.
   *
   * @return
   */
  public void voidReturnsNothing() {}

  /**
   * Constructs.
   *
   * @return something
   */
  public MethodTags() {}

  /** {@inheritDoc} */
  public int inherits(int a) {
    return 1;
  }

  /** Spaced { @inheritDoc }. */
  public int inheritsSpaced(int a) {
    return 1;
  }

  /** Lower case {@inheritdoc} is nothing. */
  public int inheritsNot(int a) {
    return 1;
  }

  /**
   * Type parameters.
   *
   * @param <T> the t
   * @param <U> unused
   * @param V without brackets
   * @param x the x
   */
  public <T, V> void generics(T x, V y) {}

  /** Overrides. */
  @Override
  public String toString() {
    return "";
  }

  /** Overrides, with the annotation written out. */
  @java.lang.Override
  public int hashCode() {
    return 1;
  }

  /** Inline. {@return the value} */
  public int inlineReturn() {
    return 1;
  }

  /**
   * Package-private methods are checked too.
   *
   * @return the value
   * @exception IOException sometimes
   * @param a first
   */
  int packagePrivate(int a, int b) throws IOException {
    return 1;
  }

  /** Private. */
  private int privateMethod(int a) {
    return 1;
  }

  /** @param a on the first line */
  public int oneLine(int a) {
    return 1;
  }

  /** @return x @param a is not a tag here */
  public int twoInOne(int a) {
    return 1;
  }

  /**
     Without asterisks.
     @param a the a
     @return something
   */
  public int noAsterisks(int a, int b) {
    return 1;
  }

  public int undocumented(int a) {
    return 1;
  }

  /**
   * A receiver needs no tag.
   *
   * @param r the r
   */
  public void receiver(MethodTags this, int r) {}

  /**
   * A record.
   *
   * @param a the a
   */
  public record Pair(int a, int b) {
    /**
     * Compact.
     *
     * @param a the a
     */
    public Pair {}

    /** Not canonical. */
    public Pair(int a) {
      this(a, 0);
    }
  }

  /** An annotation. */
  public @interface Marker {
    /** No return tag. */
    int value();

    /**
     * Has one.
     *
     * @return the name
     */
    String name();
  }

  /** An interface in a class that is not public. */
  interface Shape {
    /** No tags. */
    int area(int scale);
  }

  /**
   * Anonymous classes are not checked; local ones are.
   *
   * @return an object
   */
  public Object nested() {
    class Local {
      /** In a local class. */
      int inLocal(int a) {
        return a;
      }
    }
    return new Object() {
      /** In an anonymous class. */
      public int inAnonymous(int a) {
        return a;
      }
    };
  }
}
