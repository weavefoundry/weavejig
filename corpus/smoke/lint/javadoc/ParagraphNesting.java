package com.example.smoke.lint.javadoc;

/** Top. */
public class ParagraphNesting {
  /**
   * First.
   * <ul>
   * <li>x
   * 
   * text in open li
   * </ul>
   */
  int f0;
  /**
   * First.
   * <ul>
   * <li>x
   * 
   * text in closed li</li>
   * </ul>
   */
  int f1;
  /**
   * First.
   * <ul>
   * 
   * text directly in ul
   * </ul>
   */
  int f2;
  /**
   * First.
   * <ol>
   * <li>x
   * 
   * text in ol li
   * </ol>
   */
  int f3;
  /**
   * First.
   * <div>
   * x
   * 
   * text in div
   * </div>
   */
  int f4;
  /**
   * First.
   * <div>
   * 
   * text at div start
   * </div>
   */
  int f5;
  /**
   * First.
   * <blockquote>
   * x
   * 
   * text in blockquote after x
   * </blockquote>
   */
  int f6;
  /**
   * First.
   * <pre>
   * x
   * 
   * text in pre
   * </pre>
   */
  int f7;
  /**
   * First.
   * <table><tr><td>
   * x
   * 
   * text in td
   * </td></tr></table>
   */
  int f8;
  /**
   * First.
   * <dl><dt>t<dd>
   * x
   * 
   * text in dd
   * </dl>
   */
  int f9;
  /**
   * First.
   * <b>
   * x
   * 
   * text in b
   * </b>
   */
  int f10;
  /**
   * First.
   * <i>x
   * 
   * text in i</i>
   */
  int f11;
  /**
   * First.
   * <p>
   * x
   * 
   * text in closed p
   * </p>
   */
  int f12;
  /**
   * First.
   * 
   * <p>x
   * 
   * text in closed p two</p>
   */
  int f13;
  /**
   * First.
   * <center>
   * x
   * 
   * text in center
   * </center>
   */
  int f14;
  /**
   * First.
   * <span>x
   * 
   * text in span</span>
   */
  int f15;
  /**
   * First.
   * <h2>x
   * 
   * text in h2</h2>
   */
  int f16;
  /**
   * First.
   * <code>x
   * 
   * text in code</code>
   */
  int f17;
  /**
   * First.
   * <a href="x">x
   * 
   * text in a</a>
   */
  int f18;
  /**
   * First.
   * <li>x
   * 
   * text after stray li
   */
  int f19;
  /**
   * First.
   * <ul>
   * <li>x
   * 
   * <p>p in li ok
   * </ul>
   */
  int f20;
  /**
   * First.
   * <ul>
   * <li>x
   * <p>p in li no blank
   * </ul>
   */
  int f21;
  /**
   * First.
   * <blockquote>
   * x
   * <p>p in blockquote no blank
   * </blockquote>
   */
  int f22;
  /**
   * First.
   * <pre>
   * x
   * <p>p in pre no blank
   * </pre>
   */
  int f23;
  /**
   * First.
   * {@code
   * x
   * 
   * text in code tag
   * <p>p in code tag}
   */
  int f24;
  /**
   * First.
   * 
   * @param x y
   * 
   * text in tag after blank
   * <p>p in tag no blank
   */
  int f25;
  /**
   * First.
   * <ul>
   * <li>x
   * 
   * </ul>
   * 
   * after list
   */
  int f26;
  /**
   * First.
   * 
   * <ul>
   * <li>x
   * </ul>
   * 
   * 
   * after list two blanks
   */
  int f27;
  /**
   * First.
   * <!--
   * 
   * text in comment
   * -->
   */
  int f28;
}
