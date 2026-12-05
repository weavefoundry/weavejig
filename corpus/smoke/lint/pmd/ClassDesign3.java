package probe.pmd;

import static java.lang.Thread.MAX_PRIORITY;

import javax.inject.Inject;

/** Probes for the PMD rules about constructors nobody needs and classes nobody can use. */
public class ClassDesign3 {

  // --- FinalFieldCouldBeStatic, continued ---

  static final int LIMIT = 10;
  final int viaConstant = LIMIT;
  final int viaQualified = ClassDesign3.LIMIT;
  final int viaJdk = Integer.MAX_VALUE;
  final int[][] twoEmpty = new int[0][0];
  final int[] emptyInit = new int[] {};
  final String[] emptyStrings = new String[0];
  final String mixed = "a" + LIMIT;
  final int length = "abc".length();
  final int[] sizedByConstant = new int[LIMIT];
  final Object lambda = (Runnable) () -> {};
  final long shifted = 1L << 3;
  final boolean compared = 1 < 2;
  final String text = """
      block""";

  static int counter;
  static final Object SHARED = new Object();
  final int viaStatic = counter;
  final Object viaShared = SHARED;
  final Object viaOther = Elsewhere.SOMETHING;
  final Object viaOtherLower = Elsewhere.something;
  final Object viaVariable = elsewhere.something;
  final Thread.State viaNested = Thread.State.NEW;
  final Object viaPackage = probe.other.Elsewhere.NAME;
  final Kind viaEnum = Kind.ONE;
  final Object viaInherited = INHERITED;
  final Object viaStaticImport = MAX_PRIORITY;
  final String viaConcat = Elsewhere.NAME + "x";
  final Object viaThis = this.counter;
  final Object viaCall = Elsewhere.NAME.toString();
  final int[] viaArray = {LIMIT};

  // --- UnnecessaryConstructor ---

  public ClassDesign3() {}

  static class PackagePrivate {
    PackagePrivate() {}
  }

  static class PublicInPackagePrivate {
    public PublicInPackagePrivate() {}
  }

  public static class PublicBoth {
    public PublicBoth() {
      super();
    }
  }

  public static class Commented {
    public Commented() {
      // why this is here
    }
  }

  private static class PrivateBoth {
    private PrivateBoth() {}
  }

  protected static class ProtectedBoth {
    protected ProtectedBoth() {}
  }

  public static class Documented {
    /** Makes one. */
    public Documented() {}
  }

  public static class BlockCommented {
    /* Makes one. */
    public BlockCommented() {}
  }

  public static class LineCommented {
    // Makes one.
    public LineCommented() {}
  }

  public interface Holder {
    class Implicit {
      public Implicit() {}
    }

    class Narrower {
      Narrower() {}
    }
  }

  public static class Throwing {
    public Throwing() throws Exception {}
  }

  public static class WithParameter {
    public WithParameter(int x) {}
  }

  public static class TwoConstructors {
    public TwoConstructors() {}

    public TwoConstructors(int x) {}
  }

  public static class WithStatement {
    public WithStatement() {
      System.out.println();
    }
  }

  public static class Injected {
    @Inject
    public Injected() {}
  }

  public static class Annotated {
    @Deprecated
    public Annotated() {}
  }

  public static class SuperWithArgument extends Throwing {
    public SuperWithArgument() throws Exception {
      super();
    }
  }

  public static class Generic<T> {
    public <U> Generic() {}
  }

  void local() {
    class Local {
      Local() {}
    }
    new Local();
  }

  enum Kind {
    ONE;

    Kind() {}
  }

  enum PrivateKind {
    ONE;

    private PrivateKind() {}
  }

  // --- MissingStaticMethodInNonInstantiatableClass ---

  static class Unusable {
    private Unusable() {}

    void work() {}
  }

  static class WithStaticMethod {
    private WithStaticMethod() {}

    static void work() {}
  }

  static class WithPrivateStaticMethod {
    private WithPrivateStaticMethod() {}

    private static void work() {}
  }

  static class WithStaticField {
    static final int VALUE = 1;

    private WithStaticField() {}
  }

  static class WithPrivateStaticField {
    private static final int VALUE = 1;

    private WithPrivateStaticField() {}
  }

  static class OneOfTwoPrivate {
    private OneOfTwoPrivate() {}

    OneOfTwoPrivate(int x) {}
  }

  static class InjectedPrivate {
    @Inject
    private InjectedPrivate() {}
  }

  static class WithNestedBuilder {
    private WithNestedBuilder() {}

    static class Builder {
      WithNestedBuilder build() {
        return new WithNestedBuilder();
      }
    }
  }

  static class WithNestedOther {
    private WithNestedOther() {}

    static class Other {}
  }

  static class NoConstructor {
    void work() {}
  }

  static class OnlyPrivateEmpty {
    private OnlyPrivateEmpty() {}
  }

  static class WithStaticInitializer {
    static {
      System.out.println();
    }

    private WithStaticInitializer() {}
  }

  abstract static class AbstractUnusable {
    private AbstractUnusable() {}

    void work() {}
  }

  enum Single {
    INSTANCE;

    private Single() {}

    void work() {}
  }

  static class StaticFactoryField {
    public static final StaticFactoryField INSTANCE = new StaticFactoryField();

    private StaticFactoryField() {}
  }

  static class Extends extends Unusable2 {
    private Extends() {}
  }

  static class Unusable2 {
    protected Unusable2() {}
  }
}
