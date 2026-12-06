package com.example.smoke.lint.takeover;

sealed class A {}
final class B extends A {}
sealed interface I permits X, Y {}
final class X implements I {}
final class Y implements I {}
sealed abstract class C {
  static final class D extends C {}
  sealed interface N {}
  record R() implements N {}
}
final class E extends C {}
non-sealed class F extends A {}
class G { sealed class H {} final class J extends H {} }
