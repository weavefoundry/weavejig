package com.example.smoke.lint.javadoc;

/** Top. */
public class Paragraphs {
  /**
   * First paragraph.
   *
   * <p>Second paragraph, correct.
   *
   * Third without p.
   * <p>Fourth without blank before.
   *
   * <p>
   * Fifth with p on its own line.
   *
   * <p> Sixth with space after p.
   *
   * <p>Seventh.</p>
   *
   * <p></p>
   *
   *
   * <p>After two blanks.
   */
  int a;

  /**
   * <p>First line has p.
   */
  int b;

  /** <p>Single line p. */
  int c;

  /**
   * First.
   * <p>
   * Tight p.
   * <p/>
   * Self closing.
   * <P>Upper.
   */
  int d;

  /**
   * First.
   *
   * <ul>
   *   <li>item
   * </ul>
   *
   * <pre>
   * code
   *
   * more code
   * </pre>
   *
   * <table><tr><td>x</td></tr></table>
   *
   * <h2>Heading</h2>
   *
   * <blockquote>Quote</blockquote>
   *
   * <p><ul><li>p before list</li></ul>
   *
   * <p><pre>p before pre</pre>
   *
   * <p><b>Bold</b> start is fine.
   *
   * {@code inline} start.
   *
   * <b>Bold</b> start without p.
   *
   * @param x tags
   *
   * continuation after blank in tag
   * <p>p in tag
   */
  int e;

  /**
   * First.
   *
   * @since 1
   */
  int f;

  /**
   *
   * Starts with blank line.
   *
   * <p>Second.
   *
   */
  int g;

  /**
   * First.<p>Inline p.
   * Text <p>mid-line p.
   *
   * <p>Text.<p>Another inline.
   */
  int h;

  /**
     No asterisks first.

     Second without p.

     <p>Third with p.
   */
  int i;
}
