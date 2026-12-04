package com.example.smoke.lint.javadoc;

/** Top. */
public class SummaryUnclosed {
  /**
   * {@code @DisabledOnOs} is used to signal that the annotated test class or
   * test method is <em>disabled</em> on one or more specified
   * {@linkplain #value operating systems} or on one or more specified
   * {@linkplain #architectures architectures}
   * 
   * <p>If operating systems <em>and</em> architectures are specified, the annotated
   * test class. More
   */
  int f0;
  /**
   * Text one
   * 
   * <p>If operating systems <em>and</em> architectures are specified, the annotated
   * test class. More
   */
  int f1;
  /**
   * Text one
   * 
   * <p>If operating systems <em>and</em> architectures. More
   */
  int f2;
  /**
   * Text one
   * 
   * <p>If operating systems architectures. More
   */
  int f3;
  /**
   * Text one
   * 
   * <p>If <em>and</em> x. More
   */
  int f4;
  /**
   * Text one
   * 
   * <p>If <em>and</em> x.
   */
  int f5;
  /**
   * Text one
   * 
   * <p>If <em>and</em> x
   */
  int f6;
  /**
   * Text one
   * 
   * <p>If <em>and.</em> x
   */
  int f7;
  /**
   * Text one
   * 
   * <p>If <em>and. y</em> x
   */
  int f8;
  /**
   * Text one
   * 
   * <p>If x. More <em>and</em>
   */
  int f9;
  /**
   * Text one
   * 
   * <p>If x. More {@code y}
   */
  int f10;
  /**
   * Text one
   * 
   * <p>If {@code y} x. More
   */
  int f11;
  /**
   * Text one
   * 
   * <p>If <br> x. More
   */
  int f12;
  /**
   * Text one
   * 
   * <p>If
   * x. More
   */
  int f13;
  /**
   * Text one <p>If <em>and</em> x. More
   */
  int f14;
  /**
   * Text one <b>If <em>and</em> x. More
   */
  int f15;
  /**
   * Text one <b>If <em>and</em> x. More</b>
   */
  int f16;
  /**
   * Text one <ul><li>If <em>and</em> x. More</ul>
   */
  int f17;
  /**
   * Text one <ul><li>If x. More</ul>
   */
  int f18;
  /**
   * Text one <ul><li>If <em>and</em> x. More</li></ul>
   */
  int f19;
  /**
   * <h2>Heading</h2>
   * <p>Then <em>and</em> text. More
   */
  int f20;
  /**
   * <h2>Heading</h2>
   * <p>Then text. More
   */
  int f21;
  /**
   * <p>No period
   * <p>second <em>and</em> p. More
   */
  int f22;
  /**
   * A builder, providing these features:
   * 
   * <ul>
   * <li>whether threads {@linkplain Thread#setDaemon daemon} threads
   * <li>a {@linkplain ThreadFactory#newThread backing thread factory}
   * </ul>
   * 
   * <p>Builders created without. More
   */
  int f23;
  /**
   * A builder:
   * 
   * <ul>
   * <li>whether
   * </ul>
   * 
   * <p>Builders created without. More
   */
  int f24;
  /**
   * A builder:
   * 
   * <ul>
   * <li>whether
   * </ul>
   * 
   * Builders created without. More
   */
  int f25;
  /**
   * A builder:
   * 
   * <ul>
   * <li>whether</li>
   * </ul>
   * 
   * <p>Builders created without. More
   */
  int f26;
  /**
   * A builder:
   * <ul><li>x</li></ul>
   * <p>Builders. More
   */
  int f27;
  /**
   * A builder:
   * <b>x</b>
   * <p>Builders. More
   */
  int f28;
  /**
   * A builder: <b>x</b> <p>Builders. More
   */
  int f29;
  /**
   * A builder: <br> <p>Builders. More
   */
  int f30;
  /**
   * A builder: {@code x} <p>Builders. More
   */
  int f31;
}
