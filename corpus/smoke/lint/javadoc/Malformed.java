package com.example.smoke.lint.javadoc;

/** Top. */
public class Malformed {
  /**
   * Stray close in description </p>.
   */
  int f0;
  /**
   * Stray close b </b> here.
   */
  int f1;
  /**
   * Open p never closed <p> text.
   */
  int f2;
  /**
   * Open b never closed <b> text.
   */
  int f3;
  /**
   * Mismatched <b><i>x</b></i>.
   */
  int f4;
  /**
   * Balanced <b>x</b>.
   */
  int f5;
  /**
   * <p>Open in description.
   * @return x </p>
   */
  int f6;
  /**
   * Desc.
   * @return <b>x
   * @see Object </b>
   */
  int f7;
  /**
   * Desc.
   * @return x </b>
   */
  int f8;
  /**
   * Desc.
   * @return x </p>
   */
  int f9;
  /**
   * Desc.
   * @return <p> x </p>
   */
  int f10;
  /**
   * Desc <ul><li>a<li>b</ul>.
   */
  int f11;
  /**
   * Desc <ul><li>a</li></ul></ul>.
   */
  int f12;
  /**
   * Desc <br> <br/> <hr> x.
   */
  int f13;
  /**
   * Desc < not a tag > and a<b and List<String>.
   */
  int f14;
  /**
   * Desc <unknown>x</unknown> <T> generic.
   */
  int f15;
  /**
   * Desc </unknown>.
   */
  int f16;
  /**
   * Desc <a href="x">link</a> <A HREF='x'>caps</A>.
   */
  int f17;
  /**
   * Desc <pre>
   * code </b>
   * </pre>.
   */
  int f18;
  /**
   * Desc {@code </b>} and {@literal </p>}.
   */
  int f19;
  /**
   * Desc <!-- comment </b> --> x.
   */
  int f20;
  /**
   * Desc &amp; &bogus; & x.
   */
  int f21;
  /**
   * Desc.
   * @see
   */
  int f22;
  /**
   * Desc.
   * @see Object
   * @param
   */
  int f23;
  /**
   * Desc.
   * @param a.b dotted
   */
  int f24;
  /**
   * Desc.
   * @throws
   */
  int f25;
  /**
   * Desc.
   * @author
   * @version
   * @since
   * @deprecated
   * @return
   * @serial
   * @exception
   */
  int f26;
  /**
   * Desc {@link }.
   */
  int f27;
  /**
   * Desc {@link Object.
   */
  int f28;
  /**
   * Desc {@unknown x} {@code}.
   */
  int f29;
  /**
   * Desc }.{ {} @ at @x.
   */
  int f30;
  /**
   * Desc <tr><td>cell</td></tr> table bits.
   */
  int f31;
  /**
   * Desc <td>cell</td>.
   */
  int f32;
  /**
   * Desc <li>item</li>.
   */
  int f33;
  /**
   * Desc <p>para</p><p>para2</p>.
   */
  int f34;
  /**
   * Desc <p><ul><li>x</li></ul></p>.
   */
  int f35;
  /**
   * Desc <code>x</code> <tt>y</tt> <em>z</em>.
   */
  int f36;
  /**
   * Desc <b>x<p>y</b>.
   */
  int f37;
  /**
   * Desc </p></p>.
   */
  int f38;
  /**
   * Desc <img src=x> <input> <col> <area> x.
   */
  int f39;
  /**
   * Desc.
   * <pre>
   * @Override
   * void f() {}
   * </pre>
   */
  int f40;
  /**
   * Desc.
   * <pre>{@code
   * @Override
   * void f() {}
   * }</pre>
   */
  int f41;
  /**
   * Desc.
   * <blockquote><pre>
   *   x
   * </pre></blockquote>
   */
  int f42;
  /**
   * Desc.
   * @param x <p>y
   * @return z
   */
  int f43;
  /**
   * Desc.
   *
   * @return z <ul><li>a</ul>
   */
  int f44;
}
