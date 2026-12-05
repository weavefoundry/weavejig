class OneStatementPerLineTypes2 {
  class C { void m() {} class D {} }
  void n() { class L {} }
  Object o = new Object() { class A {} };
  enum E { X; class N {} }
  record R() { record S() {} }
  class F {
    class G {} }
  class H
  { class I {} }
  @interface An { @interface Bn {} }
  enum E2 { X; enum E3 { Y } }
}
