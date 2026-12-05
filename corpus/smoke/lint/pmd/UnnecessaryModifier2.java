package pmd;

abstract interface UnnecessaryModifier2 {
  abstract interface Nested {}
  final record R(int a) {}
  abstract @interface A {}
  class C {
    static final record S(int a) {}
    abstract interface I {}
    final record T() {}
    static abstract interface J {}
  }
}
