package com.example.smoke.lint.takeover;

/**
 * Probes of the rule about where block tags are. A tag in the text, as @since 1.0 here.
 *
 * @author someone, not @version 2
 */
public class BlockTags {
  /**
   * Text with @param x in it.
   * And @return at the end of a line: @throws
   * An address: someone@example.com, a{@code @since} in code, and {@link #a @deprecated}.
   * * @see after a second asterisk
   * @param first a real tag, with @exception inside
   */
  int a;

  /** One line with @deprecated in it. */
  int b;

  /**
   * <pre>
   * @Override in an example
   *   @Test indented
   * </pre>
   * Text @custom and @todo, which are not Javadoc's.
   * Text\@since escaped and @@since doubled.
   * @since 1.0
   *   @version indented counts as a tag
   */
  int c;

  /**
   * Starts the tags.
   *
   * @return the value @see nothing
   *     continued @serial here
   */
  int d() {
    return 0;
  }

  /* Not Javadoc: @param x */
  int e;

  // Not Javadoc either: @return
  int f;
}
