package com.example.smoke.lint.javadoc;

/** Top. */
public class Attributes {
  /**
   * Generic (using <N, E>) here.
   * @since 1
   */
  int f0;
  /**
   * Generic <K,V> here.
   * @since 1
   */
  int f1;
  /**
   * Generic <K, V> here.
   * @since 1
   */
  int f2;
  /**
   * Tag <a b> here.
   * @since 1
   */
  int f3;
  /**
   * Tag <a b=c> here.
   * @since 1
   */
  int f4;
  /**
   * Tag <a b= c> here.
   * @since 1
   */
  int f5;
  /**
   * Tag <a b = c> here.
   * @since 1
   */
  int f6;
  /**
   * Tag <a b="c" d='e'> here.
   * @since 1
   */
  int f7;
  /**
   * Tag <a 1> here.
   * @since 1
   */
  int f8;
  /**
   * Tag <a "x"> here.
   * @since 1
   */
  int f9;
  /**
   * Tag <a b=> here.
   * @since 1
   */
  int f10;
  /**
   * Wildcard <? extends T> here.
   * @since 1
   */
  int f11;
  /**
   * Bound <T extends Foo> here.
   * @since 1
   */
  int f12;
  /**
   * Bound <T extends Comparable<T>> here.
   * @since 1
   */
  int f13;
  /**
   * Tag <a.b> here.
   * @since 1
   */
  int f14;
  /**
   * Tag <a/b> here.
   * @since 1
   */
  int f15;
  /**
   * Tag <a b/> here.
   * @since 1
   */
  int f16;
  /**
   * Tag <a-b c-d="e"> here.
   * @since 1
   */
  int f17;
  /**
   * Tag <a b:c="d"> here.
   * @since 1
   */
  int f18;
  /**
   * Tag <a b.c="d"> here.
   * @since 1
   */
  int f19;
  /**
   * Tag <a href=http://x.y/z?a=b&c=d> here.
   * @since 1
   */
  int f20;
  /**
   * Tag <a href="x" > here.
   * @since 1
   */
  int f21;
  /**
   * Tag <a\thref="x"> here.
   * @since 1
   */
  int f22;
  /**
   * Tag <a href="x>y"> here.
   * @since 1
   */
  int f23;
  /**
   * Tag <a href='it"s'> here.
   * @since 1
   */
  int f24;
  /**
   * Tag <a href="unterminated> here.
   * @since 1
   */
  int f25;
  /**
   * Tag <E> and <E[]> here.
   * @since 1
   */
  int f26;
  /**
   * Tag <E[]> here.
   * @since 1
   */
  int f27;
  /**
   * Tag <int> and <1> here.
   * @since 1
   */
  int f28;
  /**
   * Tag <a b c d> here.
   * @since 1
   */
  int f29;
  /**
   * Tag <a (b)> here.
   * @since 1
   */
  int f30;
  /**
   * Tag <a #b> here.
   * @since 1
   */
  int f31;
  /**
   * Tag <a b;> here.
   * @since 1
   */
  int f32;
  /**
   * Tag <a @b> here.
   * @since 1
   */
  int f33;
  /**
   * Tag <a {b}> here.
   * @since 1
   */
  int f34;
  /**
   * Tag <a *> here.
   * @since 1
   */
  int f35;
  /**
   * Tag <a _b $c> here.
   * @since 1
   */
  int f36;
  /**
   * Tag <a b|c> and <a b+c> here.
   * @since 1
   */
  int f37;
  /**
   * Tag <a !b> here.
   * @since 1
   */
  int f38;
  /**
   * Tag <a %> here.
   * @since 1
   */
  int f39;
  /**
   * Tag <a &amp;> here.
   * @since 1
   */
  int f40;
  /**
   * Close </a b> here <a>.
   * @since 1
   */
  int f41;
}
