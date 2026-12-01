package com.example.smoke.lint.javadoc;

/** Top. */
public class SummaryAfterTags {
  /**
   * No period
   * 
   * @throws Exception Thrown if it fails.
   */
  int f0;
  /**
   * No period
   * @throws Exception Thrown if it fails.
   */
  int f1;
  /**
   * No period
   * 
   * @throws Exception thrown
   */
  int f2;
  /**
   * No period
   * 
   * @throws Exception. thrown
   */
  int f3;
  /**
   * No period
   * 
   * @param x thing.
   */
  int f4;
  /**
   * No period
   * 
   * @param x thing. More
   */
  int f5;
  /**
   * No period
   * 
   * @param x thing
   */
  int f6;
  /**
   * No period
   * 
   * @return thing.
   */
  int f7;
  /**
   * No period
   * 
   * @return thing. More
   */
  int f8;
  /**
   * No period
   * 
   * @since 1.0
   */
  int f9;
  /**
   * No period
   * 
   * @since 1. 0
   */
  int f10;
  /**
   * No period
   * 
   * @see Object.
   */
  int f11;
  /**
   * No period
   * 
   * @see Object. More
   */
  int f12;
  /**
   * No period
   * 
   * @deprecated gone. Use other
   */
  int f13;
  /**
   * No period
   * 
   * @deprecated gone.
   */
  int f14;
  /**
   * No period
   * 
   * @author me. you
   */
  int f15;
  /**
   * No period
   * 
   * @custom x. y
   */
  int f16;
  /**
   * No period
   * @return thing. More
   */
  int f17;
  /**
   * No period
   * @param x thing. More
   */
  int f18;
  /**
   * No period
   * @since 1
   * @return thing. More
   */
  int f19;
  /**
   * No period
   * 
   * @param x a
   * @param y b. c
   */
  int f20;
  /**
   * No period
   * 
   * @param x a
   *     b. c
   */
  int f21;
  /**
   * No period
   * 
   * @param x a
   *     b.
   * @return z
   */
  int f22;
  /**
   * No period
   * 
   * @param x {@code a. b} c
   */
  int f23;
  /**
   * No period
   * 
   * @param x <b>a. b</b> c
   */
  int f24;
  /**
   * Text <p>para. more</p>
   */
  int f25;
  /**
   * Text <p>para.
   * </p>
   */
  int f26;
  /**
   * Text
   * <p>
   * Para. More
   * </p>
   */
  int f27;
  /**
   * Text
   * <p>
   * Para.
   * </p>
   */
  int f28;
  /**
   * Text
   * <p>
   * Para {@code x}.
   * </p>
   */
  int f29;
  /**
   * Text <b>bold.
   * </b> end
   */
  int f30;
  /**
   * Text <ul><li>item. more</li></ul>
   */
  int f31;
  /**
   * Text <ul>
   * <li>item.
   * </ul>
   */
  int f32;
  /**
   * Text
   * <pre>
   * code. more
   * </pre>
   */
  int f33;
  /**
   * Text
   * 
   * <p>Unclosed para. More
   */
  int f34;
  /**
   * Text
   * 
   * <p>Unclosed para.
   */
  int f35;
  /**
   * Text <i>it. more</i>
   */
  int f36;
  /**
   * Text <i>it.
   * </i>
   */
  int f37;
}
