package probe.pmd;

import java.util.Comparator;

/** Probes for the PMD rules about constructors, the order of fields, and visibility. */
public class ClassDesign7 {

  int first;

  static {
    System.out.println();
  }

  static int afterStaticInitializer;
  int instanceAfterStaticInitializer;

  {
    first = 1;
  }

  static int afterInitializer;
  int instanceAfterInitializer;

  enum Before {
    ONE
  }

  int afterEnum;

  interface BeforeInterface {}

  int afterInterface;

  @interface BeforeAnnotation {}

  int afterAnnotation;

  record BeforeRecord() {}

  int afterRecord;

  protected static class ProtectedInPublic {
    public int field;
  }

  interface Holder {
    class InInterface {
      public int field;
    }
  }

  static class Nested {
    static int nestedStatic;
    public static int nestedPublicStatic;
    protected static int nestedProtectedStatic;
    private static int nestedPrivateStatic;
    static final int NESTED_FINAL = 1;
  }

  int afterClass;

  Comparator<String> anonymous =
      new Comparator<String>() {
        int inside;

        @Override
        public int compare(String a, String b) {
          return 0;
        }

        int afterMethodInside;
      };

  Object lambda = (Runnable) () -> {};

  void method() {}

  int afterMethod;
  static final int CONSTANT_AFTER_METHOD = 1;
  int a, b;

  ClassDesign7() {}

  int afterConstructor;

  // --- AtLeastOneConstructor ---

  class InnerNoConstructor {
    int field;
  }

  static class StaticNoConstructor {
    int field;
  }

  class InnerEmpty {}

  class InnerOnlyStatic {
    static int field;

    static void method() {}
  }

  class InnerMixed {
    static int field;

    void method() {}
  }

  class InnerOnlyNested {
    class Deeper {
      Deeper() {}
    }
  }

  class InnerOnlyInitializer {
    {
      System.out.println();
    }
  }

  class InnerOnlyStaticInitializer {
    static {
      System.out.println();
    }
  }

  abstract class InnerAbstract {
    abstract void method();
  }

  interface NoConstructorInterface {
    void method();
  }

  enum NoConstructorEnum {
    ONE
  }

  record NoConstructorRecord(int x) {}

  void locals() {
    class Local {
      int field;
    }
    new Local();
    new Object() {
      int field;
    };
  }

  @lombok.Data
  class InnerLombok {
    int field;
  }

  @Deprecated
  class InnerAnnotated {
    int field;
  }
}

class TopLevelOnlyStatic {
  static int field;

  public static void method() {}
}

class TopLevelEmpty {}

class TopLevelOnlyStaticField {
  static int field;
}

class TopLevelOnlyStaticMethod {
  static void method() {}
}

class TopLevelMixed {
  static int field;
  public int instance;

  public void method() {}

  public TopLevelMixed() {}

  public static void staticMethod() {}

  @Override
  public String toString() {
    return "";
  }

  public int hashCode() {
    return 0;
  }

  public class PublicNested {
    public int field;
  }

  public interface PublicInterface {
    void method();
  }

  public enum PublicEnum {
    ONE;

    public void method() {}
  }

  public record PublicRecord(int x) {}

  public static void main(String[] args) {}

  @Override
  public Object clone() {
    return this;
  }

  abstract static class Base {
    abstract void hidden();

    public abstract void shown();

    public static void helper() {}
  }

  static class Derived extends Base {
    public void hidden() {}

    public void shown() {}

    public static void helper() {}
  }

  protected static class ProtectedNested {
    public int field;
  }

  private static class PrivateNested implements Runnable {
    public int field;

    public PrivateNested() {}

    public void run() {}

    public void other() {}
  }

  interface PackageInterface {
    public int CONSTANT = 1;

    public void method();
  }

  enum PackageEnum {
    ONE;

    public int field;

    public void method() {}
  }

  record PackageRecord(int x) {
    public PackageRecord {}

    public void method() {}
  }

  Object anonymous =
      new Object() {
        public int field;

        public void method() {}
      };
}
