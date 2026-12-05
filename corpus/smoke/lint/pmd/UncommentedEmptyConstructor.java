package pmd;

class UncommentedEmptyConstructor {
  enum E { A; E() {} }
  record R(int a) { R {} }
  record R2(int a) { R2(int a) { this.a = a; } R2() { this(1); } }
  record R3(int a) { R3(String s) {} }
  UncommentedEmptyConstructor() {}
  UncommentedEmptyConstructor(int x) { super(); }
  private UncommentedEmptyConstructor(String s) {}
}
