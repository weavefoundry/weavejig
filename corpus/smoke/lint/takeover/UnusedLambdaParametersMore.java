package com.example.smoke.lint.takeover;

import java.util.function.BiFunction;

class UnusedLambdaParametersMore {
  BiFunction<String, String, String> f =
      (final
          String a,
       @SuppressWarnings("x")
          String b) -> "x";
  void m() {
    try {
      m();
    } catch (
        IllegalStateException
        | IllegalArgumentException
        e) {
      m();
    } catch (final
        RuntimeException e) {
      m();
    }
  }
}
