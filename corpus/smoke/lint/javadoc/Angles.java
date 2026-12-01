package com.example.smoke.lint.javadoc;

/** Top. */
public class Angles {
  /**
   * Space after x < y.
   */
  int f0;
  /**
   * Tight a<b.
   */
  int f1;
  /**
   * Tight a<b c.
   */
  int f2;
  /**
   * Generic List<String> here.
   */
  int f3;
  /**
   * Generic Map<String, List<Integer>> here.
   */
  int f4;
  /**
   * Angle a < b > c.
   */
  int f5;
  /**
   * Number 1 <2.
   */
  int f6;
  /**
   * Empty <> pair.
   */
  int f7;
  /**
   * Less-equal x <= y and arrow <- and <-- .
   */
  int f8;
  /**
   * Close angle only x > y and -> arrow.
   */
  int f9;
  /**
   * Tag with newline <a
   * href="x">link</a>.
   */
  int f10;
  /**
   * Unclosed tag at end <b
   */
  int f11;
  /**
   * Attribute no value <td nowrap>x</td>.
   */
  int f12;
  /**
   * Attribute odd <a href=x y=z>l</a> <font size=+1>x</font>.
   */
  int f13;
  /**
   * Self closing <p/> and <br /> ok.
   */
  int f14;
  /**
   * Upper <P> and <BR> and <B>x</B>.
   */
  int f15;
  /**
   * Tag with digit <h1>x</h1> <h7>y</h7>.
   */
  int f16;
  /**
   * Tag with dash <my-tag>x</my-tag> and colon <x:y>z</x:y>.
   */
  int f17;
  /**
   * Entity &lt;b&gt; and &#60; and &#x3c; ok.
   */
  int f18;
  /**
   * Bad entity &; &# &lt alone.
   */
  int f19;
  /**
   * Close with space </ b> and <b>x</b >.
   */
  int f20;
  /**
   * Double << and >>.
   */
  int f21;
  /**
   * Comment <!-- x --> and <!-- unclosed.
   */
  int f22;
  /**
   * CDATA <![CDATA[ x ]]> and <?pi?> and <!DOCTYPE x>.
   */
  int f23;
  /**
   * Brace {@code List<String>} and {@link List<String>}.
   */
  int f24;
  /**
   * Inline nested {@code {x} y} and {@code {x y}.
   */
  int f25;
  /**
   * Unbalanced brace } alone and { alone.
   */
  int f26;
  /**
   * Link forms {@link #m()} {@link Object#equals(Object) eq} {@linkplain Object o}.
   */
  int f27;
  /**
   * Link bad {@link Object#} and {@link #}.
   */
  int f28;
  /**
   * Value {@value} {@value #X} {@docRoot} {@inheritDoc}.
   */
  int f29;
  /**
   * At sign bob@example.com and @ alone and @@ twice.
   */
  int f30;
  /**
   * Star * and slash / and backslash \ and tabs	here.
   */
  int f31;
  /**
   * Unicode é ü 日本 and emoji 😀.
   */
  int f32;
  /**
   * Dollar ${x} and #{y} and %s.
   */
  int f33;
  /**
   * Tag line.
   * @notatag because no star? no this has star
   */
  int f34;
  /**
   * Email line.
   * bob@example.com starts continuation? no
   */
  int f35;
  /**
   * Line starting with at.
   * @ alone
   */
  int f36;
  /**
   * Line starting with number tag.
   * @1abc x
   */
  int f37;
  /**
   * Open tag split.
   * <a href="x"
   *    title="y">z</a>
   */
  int f38;
  /**
   * Snippet {@snippet :
   *   int x = 1; // @highlight
   * }
   */
  int f39;
  /**
   * Snippet2 {@snippet lang=java :
   *   if (a < b) { }
   * }
   */
  int f40;
  /**
   * Index {@index foo bar} {@summary x} {@systemProperty a.b}.
   */
  int f41;
  /**
   * Return inline {@return the x}.
   */
  int f42;
}
