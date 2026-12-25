package com.example.smoke.lint.checkstyle;
class SeeTagClasses {
  /** @see #SeeTagClasses()
   * @see #x */
  int a;
  /** @see #In()
   * @see #x */
  class In {
    /** @see #In()
     * @see #x */
    int a;
    /** @see #SeeTagClasses()
     * @see #x */
    int b;
    /** @see #A#b()
     * @see SeeTagClasses.In#In()
     * @see SeeTagClasses.In#x */
    int c;
  }
  /** @see #SeeTagClasses()
   * @see #x
   * @see #foo()
   * @see #SeeTagClasses(int) */
  SeeTagClasses() { }
  /** @see #R()
   * @see #x
   * @see #foo()
   * @see #R(int) */
  record R(int x) { }
}
/** @see #JS2b()
 * @see #x
 * @see #foo()
 * @see #JS2b(int) */
class JS2b { }
