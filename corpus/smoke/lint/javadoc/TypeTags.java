package com.example.smoke.lint.javadoc;

/**
 * The tags of a type's comment.
 *
 * @param <T> the t
 * @param <U> unused
 * @author someone
 * @version 1.0
 * @since 1
 * @see Object
 * @deprecated no
 * @apiNote the JDK's own tags are unknown
 * @custom so is this
 */
public class TypeTags<T, V> {
  /** No tags. */
  public static class NoTags<A, B> {}

  /** {@inheritDoc} does not excuse a type. */
  public static class Inherits<A> {}

  /**
   * A record's components are parameters.
   *
   * @param a the a
   * @param c not a component
   */
  public record Pair<Q>(int a, int b) {}

  /** Generated code is not checked. */
  @Generated
  public static class GeneratedCode<A> {}

  /** Qualified, the annotation does not count. */
  @javax.annotation.processing.Generated("x")
  public static class GeneratedQualified<A> {}

  /** Private types are checked. */
  private static class Hidden<A> {}

  /**
   * An enum has no type parameters.
   *
   * @param <X> x
   */
  enum Color {
    RED
  }

  /**
   * A tag that names nothing.
   *
   * @param
   */
  static class Nameless<A> {}

  void method() {
    /** Local classes are checked. */
    class Local<A> {}
    new Object() {
      /** Classes in anonymous classes are not. */
      class Inner<A> {}
    };
  }
}
