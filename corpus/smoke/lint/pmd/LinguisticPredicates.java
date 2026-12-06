package com.example.smoke.lint.pmd;

import java.util.function.*;
import com.google.common.base.Predicate;

class LinguisticPredicates {
  java.util.function.Predicate<String> isA;
  BiPredicate<String, String> isB;
  IntPredicate isC;
  LongPredicate isD;
  DoublePredicate isE;
  BooleanSupplier isF;
  Supplier<Boolean> isG;
  Function<String, Boolean> isH;
  q.Predicate<String> isI;
  UnaryOperator<Boolean> isJ;
  Predicate<String> isK;
  Mine isL;
  Mine2 isM;
  Other isN;
  interface Mine extends java.util.function.Predicate<String> { }
  interface Mine2 extends IntPredicate { }
  void f() {
    java.util.function.Predicate<String> isA = null;
    IntPredicate isC = null;
    var isV = 1;
  }
  LinguisticPredicates setA(int a) { return this; }
  com.example.smoke.lint.pmd.LinguisticPredicates setC(int c) { return this; }
  Other setD(int d) { return null; }
  Object setE(int e) { return this; }
}
class LinguisticSetters<T> {
  LinguisticSetters<T> setA(int a) { return this; }
  LinguisticSetters setB(int b) { return this; }
  LinguisticSetters<?> setC(int c) { return this; }
  LinguisticSetters<String> setD(int d) { return null; }
  com.example.smoke.lint.pmd.LinguisticSetters<T> setE(int e) { return this; }
  <U> LinguisticSetters<U> setF(int e) { return null; }
  Inner setG(int g) { return null; }
  class Inner {
    LinguisticSetters<T> setA(int a) { return null; }
    Inner setB(int a) { return null; }
    LinguisticSetters<T>.Inner setC(int a) { return null; }
    LinguisticSetters.Inner setD(int a) { return null; }
  }
}

class LinguisticPrefixes {
  int is;
  int can;
  int has() { return 0; }
  void get() { }
  int set() { return 0; }
  void to() { }
  void as() { }
  int is() { return 0; }
  void f() { int has = 1; int should = 2; }
  void a_to_b() { }
  void aTo() { }
  void a_To_b() { }
  void toX() { }
  void to_x() { }
  int is_x() { return 0; }
  int isx() { return 0; }
  void aToB() { }
  void aTob() { }
  void aTo1() { }
  int is1() { return 0; }
  int is_() { return 0; }
}
