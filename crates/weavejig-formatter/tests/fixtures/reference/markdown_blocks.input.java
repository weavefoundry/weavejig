class M {
  /// aa   bb
  ///
  /// Setext
  /// ======
  /// text
  int f0;

  /// aa   bb
  ///
  /// Setext
  /// ------
  /// text
  int f1;

  /// aa   bb
  ///
  /// | a | b |
  /// |---|---|
  /// | 1 |  2 |
  int f2;

  /// aa   bb
  ///
  /// > cc   dd
  /// > ee
  ///
  /// ff
  int f3;

  /// aa   bb
  /// > cc   dd
  int f4;

  /// aa   bb
  ///
  /// > cc   dd
  /// ee
  int f5;

  /// > cc   dd
  ///
  /// ee   ff
  int f6;

  /// > - cc   dd
  /// > - ee
  int f7;

  /// > cc   dd
  /// >
  /// > ee
  int f8;

  /// aa   bb
  ///
  /// ***
  /// cc
  int f9;

  /// aa   bb
  /// ***
  /// cc
  int f10;

  /// aa   bb
  /// - - -
  /// cc
  int f11;

  /// aa   bb
  /// ___
  /// cc
  int f12;

  /// aa   bb
  ///
  /// [ref]: http://example.com
  /// cc
  int f13;

  /// aa   bb
  /// [ref]: http://example.com
  /// cc   dd
  int f14;

  /// aa   bb
  ///
  /// | not a table
  int f15;

  /// aa   bb
  ///
  /// a | b
  /// --|--
  /// c | d
  ///
  /// ee
  int f16;

  /// aa   bb
  ///
  /// <table>
  /// <tr><td>x   y</td></tr>
  /// </table>
  int f17;

  /// aa   bb
  ///
  /// <div>
  /// x   y
  /// </div>
  ///
  /// cc   dd
  int f18;

  /// aa   bb
  ///
  /// <!-- x   y
  /// z -->
  int f19;

  /// aa   bb
  /// <b>x   y</b> <i>z</i>
  /// <h2>  Head  </h2>
  /// text
  int f20;

  /// aa   bb
  /// <blockquote>x   y</blockquote>
  /// <p>
  /// cc
  /// </p>
  /// dd
  int f21;

  /// aa   bb
  /// <ul>
  ///   <li>x   y
  ///   <li>z
  ///   </li>
  /// </ul>
  /// cc
  int f22;

  /// aa   bb
  /// <pre>x   y
  ///   z</pre>
  /// cc
  int f23;

  /// aa   bb
  /// <pre>{@code
  /// x   y
  ///   z
  /// }</pre>
  /// cc
  int f24;

  /// aa   bb
  /// {@snippet :
  ///   x   y
  /// }
  /// cc
  int f25;

  /// aa   bb {@code x
  ///    y   z} cc
  int f26;

  /// aa   bb ``x   y``  `a
  /// b` cc
  int f27;

  /// aa   bb `unclosed   x
  int f28;

  /// aa   bb
  ///
  /// - ```
  ///   code   x
  ///     y
  ///   ```
  /// - cc
  int f30;

  /// - aa   bb
  ///
  ///       code   x
  ///
  /// - cc
  int f31;

  /// aa   bb
  ///
  /// # H
  ///
  /// # H2 #
  /// #hash
  /// ####### seven
  int f32;

  /// aa   bb {@link Foo
  /// #bar} cc
  int f33;

  /// aa   bb
  /// <https://example.com/a   b> https://example.com/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  int f34;

  /// aa   bb
  /// 	tab
  int f35;
}
