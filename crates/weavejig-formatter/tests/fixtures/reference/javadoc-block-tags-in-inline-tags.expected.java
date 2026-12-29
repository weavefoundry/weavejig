class A {
  /** Some text {@code foo   bar
   * baz   qux
   * @see   Foo   bar
   *    more   text
   * @param x
   * } after   it
   * more */
  int a;

  /** Some text {@code foo bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux
   * @see Foo bar bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux foo bar bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux foo bar baz qux
   * more   text
   * } after   it
   * more */
  int a;

  /** Some text {@code foo
   *
   * @see Foo
   *
   * more   text
   * } after   it
   * more */
  int a;

  /** Some text {@code foo
   * @see Foo
   */
  int a;

  /** Some text {@code foo @Foo } x */
  int a;

  /** Some text {@code foo @1 } x */
  int a;

  /** Some text {@code foo
   *   @foo
   * } x */
  int a;

  /** Some text {@code foo @foo } x */
  int a;

  /** Some text {@code
   * @foo
   * } x */
  int a;

  /** Some text {@foo {@code
   * @foo
   * }} x */
  int a;

  /**
   * @see {@code foo
   * @see Foo
   * } x */
  int a;

  /**
   * @see x-
   * @see Foo
   */
  int a;

  /**
   * {@code x-
   * foo}
   * {@code x-
   * @foo}
   * x-
   * {@code foo}
   * x-
   * foo {@code x -
   * foo} left-
   * or-
   * right a- (b)
   * a-
   * (b) a-
   * 1 1-
   * b a-
   *
   * b _-
   * b b-
   * _ é-
   * b
   * well--
   * known
   */
  int a;

  /**
   * <a href="x-y">z</a> <a href="z-y" > z</a> <a href="z-y">z</a> <A HREF="z-y"> z</A> <a
   * hreF="z-y"> z</a> <a b="c" href="ftp://z-y">z</a> <a b="c" href=x>z</a> <a href='x'>z</a> <a
   * href="x" b=c> z</a> <a href="x" href="b">z</a> <a href="x y"> z</a> <a href="x>y"> z</a> <a
   * HREF="ftp://x.y/z"> z</a> <a HREF="http://x.y/z"> z</a> <a HREF="x"> z</a> <a href="x">z</a> <a
   * HREF="x"> z</a> <a href="x">z</a> href="x">y
   */
  int a;

  /** a {@link b c-d} */
  int a;

  /**
   * @{@code null}
   */
  int a;

  /**
   * @
   */
  int a;

  /**
   * @a
   */
  int a;

  /**
   * @Foo
   */
  int a;

  /** <b>@foo</b> */
  int a;

  /**
   * foo
   *
   * <p>a
   *
   * <p>b
   *
   * <p a>c
   *
   * <p a >c
   *
   * <p>d
   *
   * <p>e
   *
   * <p>e
   *
   * <p a/>f
   *
   * <p\t>g x x
   *
   * <p\n/>x
   */
  int a;

  /** foo */
  int a;

  /**
   * foo
   *
   * <p>foo
   */
  int a;
}
