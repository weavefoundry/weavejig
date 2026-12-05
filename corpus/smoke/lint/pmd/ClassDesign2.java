package probe.pmd;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;

/** Probes for the PMD rules about abstract classes, constructors and constants. */
public abstract class ClassDesign2 {

  // --- EmptyMethodInAbstractClassShouldBeAbstract ---

  public void empty() {}

  public void commented() {
    // nothing to do
  }

  public Object returnsNull() {
    return null;
  }

  public int returnsZero() {
    return 0;
  }

  public String returnsEmpty() {
    return "";
  }

  public boolean returnsFalse() {
    return false;
  }

  public int returnsOne() {
    return 1;
  }

  public Object returnsNullParenthesized() {
    return (null);
  }

  public long returnsZeroLong() {
    return 0L;
  }

  public double returnsZeroDouble() {
    return 0.0;
  }

  public char returnsChar() {
    return '\0';
  }

  public native void nativeMethod();

  public synchronized void synchronizedEmpty() {}

  public final void finalEmpty() {}

  private void privateEmpty() {}

  static void staticEmpty() {}

  protected void withStatement() {
    empty();
  }

  public abstract void reallyAbstract();

  static class Concrete {
    void empty() {}
  }

  abstract static class NestedAbstract {
    void empty() {}

    Object nothing() {
      return null;
    }

    Runnable r =
        new Runnable() {
          @Override
          public void run() {}
        };
  }

  // --- AbstractClassWithoutAbstractMethod, AbstractClassWithoutAnyMethod ---

  abstract static class OnlyConcrete {
    void work() {}
  }

  abstract static class OnlyFields {
    int field;
    String other;
  }

  abstract static class Nothing {}

  abstract static class OnlyConstructor {
    protected OnlyConstructor() {}
  }

  abstract static class OnlyStatic {
    static void helper() {}
  }

  abstract static class WithAbstract {
    abstract void work();
  }

  abstract static class Extending extends OnlyConcrete {
    void more() {}
  }

  abstract static class ExtendingEmpty extends OnlyConcrete {}

  abstract static class Implementing implements Runnable {
    void more() {}
  }

  abstract static class ImplementingEmpty implements Serializable {}

  abstract static class OnlyInitializer {
    {
      System.out.println();
    }
  }

  abstract static class OnlyNestedClass {
    static class Deep {}
  }

  @Deprecated
  abstract static class Annotated {
    int field;
  }

  // --- FinalFieldCouldBeStatic ---

  static class Constants {
    final int number = 42;
    public final String text = "text";
    private final boolean flag = true;
    final double sum = 1.0 + 2;
    final String joined = "a" + "b";
    final int negative = -1;
    final char letter = 'c';
    final long cast = (long) 1;
    final Object nothing = null;
    final int[] emptyArray = new int[0];
    final int[] emptyBraces = {};
    final int[] filled = {1, 2};
    final Object[] sized = new Object[3];
    final List<String> list = new ArrayList<>();
    final String method = String.valueOf(1);
    final int other = number;
    final int parenthesized = (7);
    final Class<?> type = String.class;
    static final int ALREADY = 1;
    int notFinal = 1;
    final int unassigned;
    final int a = 1, b = 2;
    final String ternary = true ? "a" : "b";
    final Integer boxed = 5;

    Constants() {
      unassigned = 1;
    }
  }

  interface InInterface {
    int IMPLICIT = 1;
  }

  enum InEnum {
    ONE;
    final int value = 3;
  }

  record InRecord(int x) {
    static final int Y = 1;
  }

  Object anonymous =
      new Object() {
        final int inner = 9;
      };
}
