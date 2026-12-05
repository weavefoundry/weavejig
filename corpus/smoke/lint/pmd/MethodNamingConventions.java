package pmd;

import org.junit.Test;
class MethodNamingConventions {
  void Bad_one() {}
  static void Static_Bad() {}
  native void Native_Bad();
  @Override public String ToString() { return ""; }
  @Test public void Test_four() {}
  @org.junit.jupiter.api.Test void Test_five() {}
  void ok() {}
  @interface An { int Anno_Bad(); int good(); }
  interface I { void I_Bad(); default void D_Bad() {} }
  enum E { A; void E_Bad() {} }
  record R(int Comp) { public int Comp() { return 0; } }
  Object o = new Object() { void Anon_Bad() {} };
}
class MethodNamingConventions3 extends junit.framework.TestCase {
  public void test() {}
  public void test_underscore() {}
  public void testGood() {}
  void test() {}
  public void helper_bad() {}
  public static void testStatic_bad() {}
}
