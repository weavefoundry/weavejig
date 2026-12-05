package probe.pmd;

import javax.inject.Inject;

/** Probes for PMD's MissingStaticMethodInNonInstantiatableClass, which looks at top-level classes. */
public class ClassDesign4 {
  private ClassDesign4() {}

  void work() {}
}

class WithStaticMethod {
  private WithStaticMethod() {}

  static void work() {}
}

class WithPrivateStaticMethod {
  private WithPrivateStaticMethod() {}

  private static void work() {}
}

class WithStaticField {
  static final int VALUE = 1;

  private WithStaticField() {}
}

class WithPrivateStaticField {
  private static final int VALUE = 1;

  private WithPrivateStaticField() {}
}

class OneOfTwoPrivate {
  private OneOfTwoPrivate() {}

  OneOfTwoPrivate(int x) {}
}

class BothPrivate {
  private BothPrivate() {}

  private BothPrivate(int x) {}
}

class InjectedPrivate {
  @Inject
  private InjectedPrivate() {}
}

class DeprecatedPrivate {
  @Deprecated
  private DeprecatedPrivate() {}
}

class WithNestedBuilder {
  private WithNestedBuilder() {}

  static class Builder {
    WithNestedBuilder build() {
      return new WithNestedBuilder();
    }
  }
}

class WithNestedOther {
  private WithNestedOther() {}

  static class Other {}
}

class WithInner {
  private WithInner() {}

  class Inner {}
}

class NoConstructor {
  void work() {}
}

class OnlyPrivateEmpty {
  private OnlyPrivateEmpty() {}
}

class WithStaticInitializer {
  static {
    System.out.println();
  }

  private WithStaticInitializer() {}
}

abstract class AbstractUnusable {
  private AbstractUnusable() {}

  void work() {}
}

enum Single {
  INSTANCE;

  private Single() {}

  void work() {}
}

class StaticSelf {
  public static final StaticSelf INSTANCE = new StaticSelf();

  private StaticSelf() {}
}

class PrivateStaticSelf {
  private static final PrivateStaticSelf INSTANCE = new PrivateStaticSelf();

  private PrivateStaticSelf() {}
}

class ExtendsOther extends NoConstructor {
  private ExtendsOther() {}
}

class WithMain {
  private WithMain() {}

  public static void main(String[] args) {}
}

class WithNestedStaticMethod {
  private WithNestedStaticMethod() {}

  static class Holder {
    static void work() {}
  }
}

class WithNestedInterface {
  private WithNestedInterface() {}

  interface Callback {}
}

class NonPublicStaticField {
  static int counter;

  private NonPublicStaticField() {}
}

final class Outer {
  private Outer() {}

  static class Nested {
    private Nested() {}

    void work() {}
  }
}
