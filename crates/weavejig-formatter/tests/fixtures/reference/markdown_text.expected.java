class M {
  /// Returns the thing. This is a long line that goes on and on and on, past the hundred columns,
  /// so must wrap somewhere. Second line.
  ///
  /// Another paragraph with two lines.
  ///
  /// After two blanks.
  int f0;

  /// - item one that is long and goes on and on and on, past the hundred columns, so must wrap
  ///   somewhere here
  /// - item two continued
  ///   - nested
  ///   - nested 2
  int f1;

  /// * star item
  /// * star two
  int f2;

  /// + plus item
  /// + plus
  int f3;

  /// 1. first
  /// 2. second
  int f4;

  /// 10) tenth
  /// 11) eleventh that is long and goes on and on and on, past the hundred columns, so must wrap
  ///     somewhere here
  int f5;

  /// # Heading
  ///
  /// text after heading
  ///
  /// ## Heading 2
  int f6;

  /// text
  ///
  /// # Heading that is long and goes on and on and on, past the hundred columns, so must wrap
  /// somewhere here
  int f7;

  /// Setext
  /// ======
  /// text
  int f8;

  /// Setext
  ///
  /// Head
  /// ----
  /// text
  int f9;

  /// text
  ///
  /// ```java
  /// int   x = 1;
  ///
  ///    y();
  /// ```
  ///
  /// text after fence
  int f10;

  /// text
  ///
  /// ~~~
  /// tilde   fence
  /// ~~~
  int f11;

  /// text
  ///
  ///     indented   code
  ///       more
  ///
  /// text
  int f12;

  /// > quote one two
  int f13;

  /// text
  /// > quote
  int f14;

  /// | a | b |
  /// |---|---|
  /// | 1 |  2 |
  int f15;

  /// text
  ///
  /// ---
  ///
  /// text
  int f16;

  /// html para
  ///
  /// <p>second
  int f17;

  /// text <ul>
  ///   <li>x </ul> text
  int f18;

  /// <pre>
  ///   keep   this
  /// </pre>
  int f19;

  /// {@code x y} and {@link Foo} and `a b` and [Foo#bar(int)][x] and [Foo bar] aaaa bbbb cccc dddd
  /// eeee [Foo baz qux](http://x.y/z "a b")
  int f20;

  /// @param x the x that is long and goes on and on and on, past the hundred columns, so must wrap
  ///   somewhere here
  /// @return something
  /// @see Foo bar
  /// @since 1
  int f21;

  /// text
  ///
  /// @param <T> foo
  int f22;

  /// text two spaces
  int f23;

  /// text\
  /// backslash
  int f24;

  /// a **bold text** and *it* __x__ aaaaaaaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb **ccccc
  /// dddddd** ee
  int f25;

  /// Title text
  ///
  /// - item
  ///
  ///   para in item
  /// - item 2
  ///
  /// text
  int f26;

  /// [ref]: http://example.com
  /// [ref2]: http://example.com
  int f27;

  /// text <br>
  /// more <br>
  /// text
  int f28;

  /// <!-- comment   x -->
  ///
  /// text
  int f29;

  /// a &amp; b \* c
  int f30;

  /// -  two spaces
  /// - and
  int f31;

  /// - [ ] task
  /// - [x] done
  int f32;

  /// text
  /// - item right after
  /// - item
  int f33;

  /// text
  /// 1. item right after
  int f34;

  /// text 2. item right after
  int f35;
}
