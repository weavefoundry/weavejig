class A {
  /** foo   bar
   * <pre>
   * @see x
   * </pre>
   */
  int a;

  /** foo   bar
   * <pre>
   *   @see x
   * </pre>
   */
  int a;

  /**
   * foo bar
   *
   * <pre>
   *   @See x
   * </pre>
   */
  int a;

  /** foo   bar
   * <pre>{@code
   *   @see x
   * }</pre>
   */
  int a;

  /** foo   bar
   * <pre><code>
   *   @see x
   * </code></pre>
   */
  int a;

  /** foo   bar
   * <code>
   *   @see x
   * </code>
   */
  int a;

  /** foo   bar
   * <table>
   *   @see x
   * </table>
   */
  int a;

  /**
   * foo bar
   * <!--
   *   @see x
   * -->
   */
  int a;

  /** foo   bar
   * {@snippet :
   *   @see x
   * }
   */
  int a;

  /**
   * foo bar
   *
   * {@snippet :
   *   @See x
   * }
   */
  int a;

  /**
   * foo bar <a
   *
   * @see="x">b</a>
   */
  int a;

  /**
   * foo bar
   *
   * <p
   * @see="x">b
   */
  int a;

  /**
   * foo bar
   *
   * <ul>
   *   <li>
   *
   * @see x
   *     </ul>
   */
  int a;

  /** foo   bar
   * <pre>
   * @see x
   */
  int a;
}
