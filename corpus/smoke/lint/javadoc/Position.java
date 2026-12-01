/** Before the package: fine. */
package com.example.smoke.lint.javadoc;

/** Before an import: documents nothing. */
import java.util.List;

/** A type. */
/* An ordinary comment in between is fine. */
public class Position<T> {
  /** Before an initializer. */
  static {}

  /** Before an instance initializer. */
  {}

  /** A field. */
  int field;

  /** An enum. */
  enum Color {
    /** A constant. */
    RED,
    /** A constant with a body. */
    GREEN {},
    /** Before the semicolon. */
    ;

    /** A constructor. */
    Color() {}
  }

  /** A record. */
  record Pair(/** A component. */ int a) {
    /** A compact constructor. */
    Pair {}
  }

  /** An annotation. */
  @interface Marker {
    /** An element. */
    int value();
  }

  /** A method. */
  void method(/** A parameter. */ int p) {
    /** A statement. */
    int x = 1;
    /** A local class. */
    class Local {}
    /** An expression statement. */
    x++;
    Runnable r = /** A lambda. */ () -> {};
    Object o =
        new Object() {
          /** A member of an anonymous class. */
          int g;
        };
    /** The end of a block. */
  }

  /** The first of two. */
  /** The second counts. */
  int two;

  /**/ int notJavadoc;

  void generic(List</** In a type argument. */ String> list) {}

  /** Before the annotation. */
  @Deprecated
  int annotated;

  @Deprecated
  /** After the annotation. */
  int annotatedBefore;

  /** The end of the class. */
}
/** The end of the file. */
