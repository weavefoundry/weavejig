package com.example.smoke.lint.javadoc;

/** Top. */
public class SummaryAnywhere {
  /**
   * Tests a.b <b>bold. More</b> end
   */
  int f0;
  /**
   * Tests a.b <b>bold.</b> end
   */
  int f1;
  /**
   * Tests a.b {@code x. y} end
   */
  int f2;
  /**
   * Tests a.b
   * 
   * @param x {@code a. b}
   */
  int f3;
  /**
   * Tests a.b
   * 
   * @param x <b>a. b</b>
   */
  int f4;
  /**
   * Tests a.b
   * 
   * @since 1.0
   * @author me
   */
  int f5;
  /**
   * Tests a.b
   * 
   * @since 1.
   */
  int f6;
  /**
   * Tests a.b
   * @throws Exception x. y
   */
  int f7;
  /**
   * Tests a.b
   * 
   * @throws Exception x.y z
   */
  int f8;
  /**
   * Tests more
   * 
   * @see a.b
   * @throws Exception x. y
   */
  int f9;
  /**
   * Tests more
   * and a.b
   * 
   * @throws Exception x. y
   */
  int f10;
  /**
   * Tests a.b
   * 
   * <p>Unclosed para. More
   */
  int f11;
  /**
   * Tests a.b
   * 
   * <p>Closed para. More</p>
   */
  int f12;
  /**
   * Tests a.b
   * <ul><li>item. more</li></ul>
   */
  int f13;
  /**
   * Tests a.b
   * <pre>
   * code. more
   * </pre>
   */
  int f14;
  /**
   * Tests a.b <!-- c. d --> end
   */
  int f15;
  /**
   * <b>a.b</b> end
   * 
   * @throws X y. z
   */
  int f16;
  /**
   * <b>a.b</b> end
   * 
   * @throws X y
   */
  int f17;
  /**
   * <p>a.b end
   * 
   * @throws X y. z
   */
  int f18;
  /**
   * Tests a.b)
   * 
   * @return x. y
   */
  int f19;
  /**
   * Tests a.b
   * 
   * @return x.
   * @since 1
   */
  int f20;
  /**
   * Tests a.b
   * 
   * @since 1
   * @return x.
   */
  int f21;
  /**
   * Tests a.b
   * 
   * @param x y
   * @return z. w
   */
  int f22;
  /**
   * Tests a.b
   * 
   * @param x y
   *     z. w
   */
  int f23;
  /**
   * Tests a.b
   * 
   * @param x. y
   */
  int f24;
  /**
   * Tests a.b
   * 
   * @param. x
   */
  int f25;
  /**
   * Tests a.b
   * 
   * @see Foo.bar
   * @see Baz. qux
   */
  int f26;
  /**
   * Tests .b
   * 
   * @return x. y
   */
  int f27;
  /**
   * Tests a.b &amp; c
   * 
   * @return x. y
   */
  int f28;
  /**
   * .
   * 
   * @return x. y
   */
  int f29;
  /**
   * Tests ab
   * 
   * {@code a.b}
   * 
   * @return x. y
   */
  int f30;
  /**
   * Tests {@code a.b} c
   * 
   * @return x. y
   */
  int f31;
  /**
   * Tests a.b
   * 
   * @return x.) y
   */
  int f32;
  /**
   * Tests a.b
   * 
   * @return x.<br> y
   */
  int f33;
  /**
   * Tests a.b
   * 
   * @return <b>x.</b> y
   */
  int f34;
  /**
   * Tests a.b
   * 
   * @return <b>x. </b> y
   */
  int f35;
}
