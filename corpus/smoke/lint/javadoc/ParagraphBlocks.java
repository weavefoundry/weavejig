package com.example.smoke.lint.javadoc;

/** Top. */
public class ParagraphBlocks {
  /**
   * First.
   * 
   * <p><ul><li>x</li></ul>
   */
  int f0;
  /**
   * First.
   * 
   * <p><ol><li>x</li></ol>
   */
  int f1;
  /**
   * First.
   * 
   * <p><dl><dt>x</dt></dl>
   */
  int f2;
  /**
   * First.
   * 
   * <p><table><tr><td>x</td></tr></table>
   */
  int f3;
  /**
   * First.
   * 
   * <p><pre>x</pre>
   */
  int f4;
  /**
   * First.
   * 
   * <p><div>x</div>
   */
  int f5;
  /**
   * First.
   * 
   * <p><h1>x</h1>
   */
  int f6;
  /**
   * First.
   * 
   * <p><h3>x</h3>
   */
  int f7;
  /**
   * First.
   * 
   * <p><blockquote>x</blockquote>
   */
  int f8;
  /**
   * First.
   * 
   * <p><hr>
   */
  int f9;
  /**
   * First.
   * 
   * <p><br>x
   */
  int f10;
  /**
   * First.
   * 
   * <p><li>x
   */
  int f11;
  /**
   * First.
   * 
   * <p><p>x
   */
  int f12;
  /**
   * First.
   * 
   * <p><address>x</address>
   */
  int f13;
  /**
   * First.
   * 
   * <p><form>x</form>
   */
  int f14;
  /**
   * First.
   * 
   * <p><b>x</b>
   */
  int f15;
  /**
   * First.
   * 
   * <p><a href="x">x</a>
   */
  int f16;
  /**
   * First.
   * 
   * <p><code>x</code>
   */
  int f17;
  /**
   * First.
   * 
   * <p><img src="x">
   */
  int f18;
  /**
   * First.
   * 
   * <p><section>x</section>
   */
  int f19;
  /**
   * First.
   * 
   * <p><center>x</center>
   */
  int f20;
  /**
   * First.
   * 
   * <p><dd>x
   */
  int f21;
  /**
   * First.
   * 
   * <p><tr><td>x</td></tr>
   */
  int f22;
  /**
   * First.
   * 
   * <p><td>x</td>
   */
  int f23;
  /**
   * First.
   * 
   * <p><thead>x</thead>
   */
  int f24;
  /**
   * First.
   * 
   * <p><fieldset>x</fieldset>
   */
  int f25;
  /**
   * First.
   * 
   * <p><noscript>x</noscript>
   */
  int f26;
  /**
   * First.
   * 
   * <p><nav>x</nav><p><header>x</header>
   */
  int f27;
  /**
   * First.
   * 
   * <p><main>x</main><p><footer>x</footer>
   */
  int f28;
  /**
   * First.
   * 
   * <p><article>x</article><p><aside>x</aside>
   */
  int f29;
  /**
   * First.
   * 
   * <p><figure>x</figure><p><details>x</details>
   */
  int f30;
  /**
   * First.
   * 
   * <p><menu>x</menu><p><dir>x</dir>
   */
  int f31;
  /**
   * First.
   * 
   * <p><h2>x</h2><p><h4>x</h4><p><h5>x</h5><p><h6>x</h6>
   */
  int f32;
  /**
   * First.
   * 
   * <p><span>x</span><p><em>x</em><p><i>x</i><p><tt>x</tt>
   */
  int f33;
  /**
   * First.
   * 
   * <p> <ul><li>space then ul</li></ul>
   */
  int f34;
  /**
   * First.
   * 
   * <p>
   * <ul><li>newline then ul</li></ul>
   */
  int f35;
  /**
   * First.
   * 
   * <p>{@code x} inline first.
   */
  int f36;
  /**
   * First.
   * 
   * <p>
   * 
   * Blank after p.
   */
  int f37;
  /**
   * First.
   * 
   * <p>
   * @since 1
   */
  int f38;
  /**
   * First.
   * 
   * <p>
   */
  int f39;
  /**
   * <p>Redundant then.
   * 
   * <p>Second.
   */
  int f40;
  /**
   * <b>Bold</b> first.
   * 
   * <p>Second.
   */
  int f41;
  /**
   * {@code x} first.
   * 
   * <p>Second.
   */
  int f42;
  /**
   * <p> Redundant with space.
   */
  int f43;
  /**
   * <p>
   * Redundant with newline.
   */
  int f44;
  /**
   * <ul><li>x</li></ul>
   * <p>After list no blank.
   */
  int f45;
  /**
   * First.
   * <ul>
   * <li>x
   * 
   * text in li after blank
   * </ul>
   */
  int f46;
  /**
   * First.
   * <p>
   * Para one.
   * 
   * Para two in closed p.
   * </p>
   */
  int f47;
  /**
   * First.
   * <blockquote>
   * 
   * text after blank in blockquote
   * </blockquote>
   */
  int f48;
  /**
   * First.
   * 
   * <p>Second.
   * 
   * @since 1
   */
  int f49;
  /**
   * First.
   * 
   *    \t
   * Text after whitespace-only star line.
   */
  int f50;
  /**
   * First.
   * 
   * <b>x</b>
   * 
   * <i>y</i> z
   * 
   * &amp; entity start
   * 
   * {@link Object} start
   * 
   * <!-- c --> comment start
   * 
   * - dash
   */
  int f51;
  /**
   * First.
   * 
   * 
   * 
   * After three blanks.
   */
  int f52;
  /**
   * First.
   * 
   * <p>Second.<p>
   */
  int f53;
  /**
   * First.
   * 
   * <p>Second.</p>
   * 
   * <p>
   */
  int f54;
  /**
   * First.
   * 
   * <p>Para with trailing <p>
   * 
   * more
   */
  int f55;
}
