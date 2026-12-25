package com.example.smoke.lint.checkstyle;
class JX {
/** <pre>{<code>x</code></pre> */
int f0;
/** <pre>
 * *<code>x</code>
 * </pre> */
int f1;
/** <pre>
 * a <code>x</code>
 * </pre> */
int f2;
/** <code>{<pre>x</pre></code> */
int f3;
/** <b>x<code>{</code><code>x</code></b> */
int f4;
/** {@link Foo <code>x</code>} */
int f5;
/** {@link Foo <pre><code>x</code></pre>} */
int f6;
/** {@literal <code>x</code>} */
int f7;
/** {@custom <code>x</code>} */
int f8;
/** {@summary <code>x</code>} */
int f9;
/** @see Foo <code>x</code> */
int f10;
/** @see <a href="x"><code>x</code></a> */
int f11;
/** @throws X <code>x</code> */
int f12;
/** @param x <code>x</code> */
int f13;
/** <pre>
 * a
 *b
 * </pre> */
int f14;
/** <pre>
 * a
 ** b
 * </pre> */
int f15;
/** <pre>
 * a
 *** b
 * </pre> */
int f16;
/** <pre>
 * a
 *
 * </pre> */
int f17;
/** <pre>
 * a
 * /* b
 * </pre> */
int f18;
/** <pre>
 * a
 b
 * </pre> */
int f19;
/** <pre>
 * a
 * *</pre> */
int f20;
/** <pre>*
 * a</pre> */
int f21;
/** <pre> *a
 * a</pre> */
int f22;
/** <code >x</code> */
int f23;
/** <code
 * a="b">x</code> */
int f24;
/** <code>x</code > */
int f25;
/** <Code>x</Code> */
int f26;
/** <code>x</CODE> */
int f27;
/** <pre>{@code
 * *x
 * }</pre> */
int f28;
/** <pre>{@literal {}</pre> */
int f29;
/** <pre>{@literal }}</pre> */
int f30;
/** <code>{@link Foo}</code> <code>{@literal @}x</code> */
int f31;
/** <code><code>x</code></code> */
int f32;
/** <p>x<code>y</code> */
int f33;
/** <code>'{'</code> */
int f34;
/** <code>{@code {}</code> */
int f35;
/** <div><pre>x</pre></div> */
int f36;
/** <a><code>x</code></a> */
int f37;
/** <code><!-- { --></code> */
int f38;
/** <code a="{">x</code> */
int f39;
/** <code><b a="{">x</b></code> */
int f40;
}
