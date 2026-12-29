class T {
  /**
   * <pre>{@code
   * a
   * }</pre>
   */
  int a;

  /**
   * <pre>{@code
   *    a {}</pre>
   */
  int a;

  /**
   * <pre>{@code
   * a {
   * }
   * b
   * }</pre>
   */
  int a;

  /**
   * <pre>{@code
   *    a {
   *    }
   * }
   * }</pre>
   */
  int a;

  /**
   * <pre>{@code
   *    a {
   *    }</pre>
   */
  int a;

  /**
   * <pre>{@code
   * a
   *
   *
   * }</pre>
   */
  int a;

  /**
   * <pre>{@code
   * }</pre>
   */
  int a;

  /** <pre>{@code}</pre> */
  int a;

  /**
   * <pre>{@code
   * a </pre>
   */
  int a;

  /**
   * <pre>{@code
   *   a
   * b
   *
   *
   * }</pre>
   */
  int a;

  /**
   * <pre>{@code
   *   a
   * b
   *
   *
   * }</pre>
   */
  int a;

  /**
   * <PRE>{@code
   * a
   * }</PRE>
   */
  int a;

  /**
   * <pre> <code>
   *   a
   * </code> </pre>
   */
  int a;

  /**
   * <pre><code>
   *   a</code></pre>
   */
  int a;

  /**
   * <pre>
   *  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   *   a</pre>
   *
   * foo
   *
   * <table>
   *  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   *   a
   *   aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   * </table>
   */
  int a;

  /**
   * foo
   *
   * {@snippet aaa }
   *
   * bar
   */
  int a;

  /**
   * foo
   *
   * {@snippet : aaa
   *  b
   * }
   *
   * bar
   */
  int a;

  /**
   * foo
   *
   * {@snippet
   *  lang = c : aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   *  b
   * }
   *
   * bar
   */
  int a;

  /**
   * foo
   *
   * {@snippet : a {} { b
   *  b
   * }
   * }
   *
   * bar
   *
   * {@snippet foo }
   *
   * {@snippet foo }
   *
   * @param
   *
   * @param foo
   *     {@snippet a b
   *   c }
   */
  int a;

  /**
   * foo aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa <code>
   * aaaaaaaaaaaaaaaaaa</code>.b b
   */
  int a;

  /**
   * foo aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   * <b>aaaaaaaaaaaaaaaaaaaaaaaa</b>.b b
   */
  int a;

  /**
   * foo aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {@code
   * aaaaaaaaaaaaaaaaaaaaaaaa}<b>.b b
   */
  int a;

  /**
   * foo aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(
   * <code>a</code> b
   */
  int a;

  /**
   * foo
   * aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   * <br>
   * foo
   */
  int a;

  /**
   * foo
   *
   * <p>aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   * foo
   */
  int a;

  /**
   * <h1>aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   * foo</h1>
   */
  int a;

  /** unclosed <code>foo   bar
   *baz */
  int a;

  /** unclosed <pre>foo   bar
   * baz */
  int a;

  /**
   * unclosed <table>foo   bar
   * baz */
  int a;

  /** unclosed   {@code foo   bar baz */
  int a;

  /** unclosed   {@snippet foo   bar baz */
  int a;

  /** unclosed {@link foo bar } } <i> <!-- foo <a> */
  int a;

  /** unclosed </code> bar */
  int a;

  /**
   * unclosed </pre>
   *
   * bar
   */
  int a;

  /**
   * unclosed </table>
   *
   * bar
   */
  int a;

  /**
   * foo
   *
   * <pre>
   *   {@code <code> }
   * </pre>
   *
   * <pre> <code> </pre>
   *
   * foo foo
   */
  int a;

  /** foo <code> <pre> </code> foo foo */
  int a;

  /** foo <code> foo </code> <code> foo <code>  foo </code>  foo </code> */
  int a;

  /**
   * foo
   *
   * <pre> foo </pre>
   *
   * <pre> foo <pre>  foo </pre>  foo </pre>
   *
   * foo
   */
  int a;

  /**
   * foo
   *
   * <table> foo <pre> </table>
   *
   * foo </pre>
   *
   * foo foo </table>
   */
  int a;
}
