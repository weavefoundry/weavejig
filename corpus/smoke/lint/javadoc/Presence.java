package com.example.smoke.lint.javadoc;

/**
 * Which declarations need a Javadoc comment, and which comments count.
 *
 * @param <T> documented
 */
public class Presence<T, V> {
  /** Doc. */ public int sameLine;
  // a line comment is not Javadoc
  public int lineComment;
  /* nor is a block comment */
  public int blockComment;
  /** Doc. */
  // a comment in between does not detach it
  public int commentBetween;
  /** Doc. */

  public int blankBetween;
  /** Doc. */
  @Deprecated
  public int beforeAnnotation;
  @Deprecated
  /** After the annotation, it documents nothing. */
  public int afterAnnotation;
  private int privateField;
  int packageField;
  protected int protectedField;
  private static final long serialVersionUID = 1L;
  /** first */
  /** second */
  public int twoComments;
  public int one, two;

  /** Doc. */
  public Presence() {}

  Presence(int x) {}

  void packageMethod() {}

  protected void protectedMethod() {}

  private void privateMethod() {}

  @Override
  public String toString() {
    return "";
  }

  @java.lang.Override
  public int hashCode() {
    return 1;
  }

  /** Doc. */
  public void documented() {}

  public void setValue(int value) {
    this.sameLine = value;
  }

  public int getValue() {
    return sameLine;
  }

  @Deprecated
  /** Doc. */
  public void commentAfterAnnotation() {}

  public <X> void generic() {}

  static class PackageNested {
    public void publicInPackageNested() {}

    public int field;
  }

  public static class PublicNested {
    public void publicInPublicNested() {}

    void packageInPublicNested() {}

    public int field;

    public PublicNested() {}
  }

  protected static class ProtectedNested {
    public void publicInProtectedNested() {}
  }

  private static class PrivateNested {
    public void publicInPrivateNested() {}

    public int field;
  }

  public interface Shape {
    void area();

    int SIDES = 1;

    default void draw() {}

    class InInterface {
      public void method() {}
    }
  }

  interface PackageShape {
    void area();
  }

  public enum Color {
    RED,
    GREEN {
      public void inConstantBody() {}

      int fieldInBody;
    };

    public void describe() {}

    Color() {}

    public int field;
  }

  public @interface Marker {
    int value();

    String name() default "";
  }

  public record Point(int x, int y) {
    public Point {}

    public Point(int x) {
      this(x, 0);
    }

    public int x() {
      return x;
    }

    public static int origin = 1;
  }

  public void local() {
    class Local {
      public void inLocal() {}

      public int field;
    }
    Object anonymous =
        new Object() {
          public void inAnonymous() {}

          public int field;
        };
    /** A comment on a local variable documents nothing. */
    int local;
  }

  public Object initializer =
      new Object() {
        public void inAnonymousOfField() {}

        int fieldOfAnonymousOfField;
      };
}
