package probe.pmd;

import java.util.List;
import java.util.function.BiFunction;

/** Probes for the PMD rules about names: short, long, or misleading. */
public class Names {

  // --- ShortVariable, LongVariable ---

  int id;
  int x, yy, zzz;
  static final int PI = 3;
  int thisNameHasSeventeen;
  int thisNameHasEighteen1;
  static final int A_CONSTANT_WITH_A_LONG_NAME = 1;

  enum E {
    A,
    BB,
    AN_ENUM_CONSTANT_WITH_A_LONG_NAME
  }

  record Rec(int a, int aComponentWithALongName) {}

  void variables(int p, String qq, List<String> aParameterWithALongName) throws Exception {
    int i = 0;
    int aLocalVariableWithALongName = 1;
    for (int j = 0, k = 1; j < k; j++) {
      i += j;
    }
    for (int aLoopVariableWithALongName = 0; aLoopVariableWithALongName < 1; aLoopVariableWithALongName++) {
      i++;
    }
    for (String s : aParameterWithALongName) {
      i += s.length();
    }
    for (String anElementWithALongName : aParameterWithALongName) {
      i += anElementWithALongName.length();
    }
    try (AutoCloseable c = null;
        AutoCloseable aResourceWithALongName = null) {
      i++;
    } catch (RuntimeException e) {
      i--;
    } catch (Exception anExceptionWithALongName) {
      i--;
    }
    BiFunction<Integer, Integer, Integer> f = (a, b) -> a + b;
    BiFunction<Integer, Integer, Integer> g = (Integer a, Integer aLambdaParameterWithALongName) -> a;
    Object o = qq;
    if (o instanceof String t && o instanceof Integer aPatternWithALongName) {
      i++;
    }
  }

  Names(int n) {}

  // --- ShortMethodName ---

  void a() {}

  void ab() {}

  void abc() {}

  interface I {
    int f();
  }

  @interface Ann {
    int id();
  }

  // --- ShortClassName ---

  static class Abcd {}

  static class Abcde {}

  interface Intf {}

  enum Enm {
    ONE1
  }

  @interface Anno {}

  record Recd() {}

  <T, Typ> void generic() {}

  // --- AvoidDollarSigns ---

  int dollar$field;

  void dollar$method(int dollar$param) {
    int dollar$local = 1;
    Runnable r = () -> {};
  }

  static class Dollar$Class {}

  interface Dollar$Interface {}

  enum Dollar$Enum {
    DOLLAR$CONSTANT
  }

  record Dollar$Record(int dollar$component) {}

  @interface Dollar$Annotation {}

  <T$> void typeParameter() {}

  // --- BooleanGetMethodName ---

  boolean getFlag() {
    return true;
  }

  Boolean getWrapped() {
    return true;
  }

  boolean getWithParameter(int which) {
    return true;
  }

  boolean isFlag() {
    return true;
  }

  boolean get() {
    return true;
  }

  boolean getter() {
    return true;
  }

  boolean get_flag() {
    return true;
  }

  int getNumber() {
    return 1;
  }

  boolean[] getFlags() {
    return null;
  }

  static boolean getStatic() {
    return true;
  }

  static class Overriding implements java.util.function.BooleanSupplier {
    @Override
    public boolean getAsBoolean() {
      return true;
    }
  }

  // --- SuspiciousEqualsMethodName, SuspiciousHashcodeMethodName ---

  public boolean equal(Object other) {
    return false;
  }

  public boolean equals(Names other) {
    return false;
  }

  public boolean equals(Object a, Object b) {
    return false;
  }

  public int equals(String other) {
    return 0;
  }

  public boolean equals(int other) {
    return false;
  }

  public boolean equals(Object a, String b) {
    return false;
  }

  public boolean equals(String a, String b) {
    return false;
  }

  public boolean equals(Object a, Object b, Object c) {
    return false;
  }

  public void equals() {}

  public boolean Equals(Object other) {
    return false;
  }

  public void equal(String other) {}

  public boolean equal(Object a, Object b) {
    return false;
  }

  @Override
  public boolean equals(Object other) {
    return false;
  }

  public int hashcode() {
    return 0;
  }

  public int Hashcode() {
    return 0;
  }

  public long HASHCODE() {
    return 0;
  }

  public int hashcode(int seed) {
    return 0;
  }

  @Override
  public int hashCode() {
    return 0;
  }

  // --- MethodWithSameNameAsEnclosingClass ---

  void Names() {}

  static class Inner {
    int Inner(int x) {
      return x;
    }

    void Names() {}

    void inner() {}
  }

  enum Kind {
    ONE;

    void Kind() {}
  }

  interface Shape {
    void Shape();
  }

  // --- AvoidUsingNativeCode ---

  static {
    System.loadLibrary("native");
    System.load("/lib/native.so");
    java.lang.System.loadLibrary("native");
    Runtime.getRuntime().loadLibrary("native");
  }

  native void nativeMethod();
}
