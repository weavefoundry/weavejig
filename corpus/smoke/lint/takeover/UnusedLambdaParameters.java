package com.example.smoke.lint.takeover;

import java.util.function.BiFunction;
import java.util.function.Function;

class UnusedLambdaParameters {
  int x;
  int x() { return 1; }
  void m(UnusedLambdaParameters obj) {
    Function<Integer, Integer> f1 = x -> 1;
    Function<Integer, Integer> f2 = x -> x;
    Function<Integer, Integer> f3 = (x) -> 1;
    Function<Integer, Integer> f4 = (Integer x) -> 1;
    Function<Integer, Integer> f5 = (var x) -> 1;
    BiFunction<Integer, Integer, Integer> b1 = (x, y) -> x;
    BiFunction<Integer, Integer, Integer> b2 = (x, y) -> { return y; };
    Function<Integer, Integer> f7 = x -> { int x2 = 1; return x2; };
    Function<Integer, Integer> f8 = x -> this.x;
    Function<Integer, Integer> f9 = x -> obj.x;
    Function<Integer, Integer> f10 = x -> x();
    Function<Integer, Function<Integer, Integer>> f11 = x -> y -> x;
    Function<Integer, Integer> f12 = x -> { Runnable r = () -> System.out.println(x); return 1; };
    Function<Integer, Integer> f13 = x -> { x = 2; return 1; };
    Function<Integer, Integer> f14 = x -> obj.x();
    Function<Integer, Integer> f15 = x -> { x++; return 1; };
    Function<Integer, Integer> f16 = (final Integer x) -> 1;
    Function<Integer, Integer> f17 = x -> UnusedLambdaParameters.this.x;
  }
}
