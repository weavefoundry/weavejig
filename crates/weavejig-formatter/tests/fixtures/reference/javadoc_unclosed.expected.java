class Fixture {
  class Z {
    /**
     * a
     *
     * <pre>{@code
     * foo
     * </pre>
     * <pre>
     * bar
     * }</pre>
     *
     * @param obj x
     */
    int a;

    /**
     * a
     *
     * <pre>{@code
     * foo
     * </pre>
     * bar
     */
    int b;

    /**
     * <pre>{@code
     * foo
     * }
     * and in <code>parameter_limit.config</code>:
     * </pre>
     *
     * <pre>{@code
     * /api/.*=150
     * /admin/.*=50
     * }</pre>
     *
     * <p>The
     */
    int c;

    /**
     * <pre>
     * foo
     * </pre>
     *
     * <pre>
     * bar
     * </pre>
     */
    int d;

    /**
     * <pre>
     * {@code foo
     * }
     * a
     * </pre>
     *
     * <pre>
     * bar
     * </pre>
     */
    int e;
  }

  class Z2 {
    /**
     * <pre>{@code
     * foo
     * </pre>
     * bar   baz
     * <p>x
     */
    int b;

    /**
     * <pre>{@code
     * foo
     * </pre>
     * bar   baz
     * <p>x }
     * <p>y
     */
    int b2;

    /**
     * <pre>{@code foo
     * </pre>
     * bar   baz
     * <p>x }
     */
    int b3;

    /**
     * <pre> {@code
     * foo
     * </pre>
     * bar   baz
     */
    int b4;

    /**
     * <pre>{@code
     * foo
     * }
     * and in x:
     * </pre>
     *
     * bar
     */
    int c;

    /**
     * <pre>{@code
     * foo
     * } a
     * </pre>
     *
     * bar
     */
    int c2;

    /**
     * <pre>{@code
     * foo
     * }
     * <b>a</b>
     * </pre>
     *
     * bar
     */
    int c3;

    /**
     * <pre>{@code
     * foo
     * }
     * a
     *
     * b
     * </pre>
     *
     * bar
     */
    int c4;

    /**
     * <pre>{@code
     * foo
     * }</pre>
     *
     * bar
     */
    int c5;

    /**
     * <pre>{@code
     * foo
     * }
     * a
     * </pre>
     *
     * bar
     */
    int c6;
  }

  class Z3 {
    /**
     * <code>{@link Foo</code>
     * x   y
     * <p>z
     */
    int a;

    /**
     * <code>{@code Foo</code> x}</code> x y
     *
     * <p>z
     */
    int b;

    /**
     * <table>{@code Foo</table> x}
     * <tr></table>
     *
     * x y
     *
     * <p>z
     */
    int c;

    /**
     * <pre>foo {
     * </pre>
     *
     * x y
     *
     * <p>z
     */
    int d;

    /**
     * <pre>
     * {@literal @}Foo {@link {@code x}
     * </pre>
     * x   y
     * <p>z
     */
    int e;

    /**
     * <pre>
     * foo }
     * {@literal @}Foo {@link x {
     * </pre>
     * x   y } }
     * <p>z
     */
    int f;

    /**
     * <pre>
     * {@literal @}Foo {
     *   {@literal @}Bar }
     * </pre>
     *
     * x y
     *
     * <p>z
     */
    int g;

    /**
     * <code>{@literal </code>}
     * x   y
     * <p>z
     */
    int h;

    /**
     * <pre>
     * {@ foo
     * </pre>
     * x   y
     */
    int i;

    /**
     * <pre>
     * {@Foo x
     * </pre>
     * x   y
     */
    int j;

    /**
     * <pre>
     * {@snippet x
     * </pre>
     * x   y
     */
    int k;
  }
}
