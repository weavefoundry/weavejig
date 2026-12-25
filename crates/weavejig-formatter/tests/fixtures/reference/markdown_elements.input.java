class Fixture {
  class M1 {
    /// <h4>Supported placeholders</h4>
    /// - {@link #A}
    /// - {@link #B}
    ///
    /// foo
    int a;

    /// <h4>Supported</h4>
    /// 1. {@link #A}
    /// ## foo
    /// ```
    /// foo
    ///   bar
    /// ```
    int b;

    /// Asks.
    /// Idempotent
    ///
    /// @throws
    ///     org.apache.Foo if x
    int c;

    /// Returns
    /// @param queue
    ///          Reference to the queue
    /// @return
    ///      true if the
    int d;

    /// Returns
    /// @param queue
    ///
    ///          Reference to the queue
    int e;

    /// @throws
    ///     Foo if x
    int f;

    /// @return
    ///     Foo if x
    int g;

    /// @return
    ///   Foo if x
    int h;

    /// @param a
    ///     Foo if x
    int i;

    /// @param a foo
    ///     Foo if x
    int i;

    /// @deprecated
    ///     Foo if x
    int i;

    /// @return
    ///     Foo if x
    ///     bar
    ///
    ///     Foo if x
    int g;

    /// @return
    /// - Foo if x
    ///     bar
    int g;
  }
  class M2 {
    /// @throws
    ///     Foo if x
    int f;

    /// @throws
    ///   Foo if x
    int f2;

    /// @throws
    /// Foo if x
    int f3;

    /// <b>x</b>
    /// - foo
    /// - bar
    int g1;

    /// <h4>x</h4>
    /// foo
    int g2;

    /// <h4>
    /// foo</h4>
    int g3;

    /// <div>x</div>
    /// - foo
    /// - bar
    int g4;

    /// <p>x
    /// - foo
    /// - bar
    int g5;

    /// <h4>x</h4> y
    /// - foo
    /// - bar
    int g6;

    /// a
    /// <h4>x</h4>
    /// - foo
    /// - bar
    int g7;

    /// <table>
    /// - foo
    /// </table>
    /// - bar
    int g8;

    /// <ul>
    /// <li>a
    /// </ul>
    /// - bar
    /// - foo
    int g9;
  }
  class M3 {
    /// a
    /// <div>x</div>
    /// - foo
    int a;

    /// - a
    /// <div>x</div>
    /// - foo
    int b;

    /// - a
    ///   <div>x</div>
    ///   - foo
    int c;

    /// <b>
    /// - foo
    /// </b>
    int d;

    /// <a href="x">
    /// - foo
    int e;

    /// a
    /// <b>
    /// - foo
    int f;

    /// <pre>
    /// - foo
    /// </pre>
    /// - foo
    int g;

    /// <div>
    ///
    /// - foo
    /// </div>
    /// - foo
    int h;

    /// <!-- x -->
    /// - foo
    int i;

    /// <!-- x
    /// - foo -->
    /// - foo
    int j;

    /// <br>
    /// - foo
    int k;

    /// <div>a\
    /// foo
    /// ---
    /// foo</div>
    int l;

    /// <div>a
    /// foo
    /// @return x
    /// foo</div>
    int m;

    ///     <div>a
    /// - foo
    int n;

    /// > <div>a
    /// > - foo
    int o;

    /// > <div>a
    /// - foo
    int p;

    /// > <div>a
    /// foo
    int q;

    /// - <div>a
    /// foo
    int r;

    /// a <br>
    /// - foo
    int s;

    /// </ul>
    /// - foo
    int t;

    /// @param x <p>x
    /// - foo
    /// - foo
    int u;

    /// @param x
    /// <p>x
    /// - foo
    int v;

    /// @param x
    /// # foo
    /// x
    int w;

    /// @return
    /// foo
    ///
    /// foo
    int x;

    /// @return
    ///         - foo
    int y;

    /// <https://foo.com>
    /// - foo
    int z;

    /// <script>
    /// - foo
    /// </script>
    int a1;

    /// <code>
    /// - foo
    /// </code>
    int a2;

    /// @return - foo
    int a4;

    /// # x
    /// <div>y
    int a5;

    /// - x
    /// <div>y
    ///
    /// z
    int a6;

    /// <div>x
    /// # y
    int a7;

    /// @return
    ///     foo
    /// - x
    int a8;

    /// > a
    /// <p>b
    /// c
    int a9;
  }
  class M4 {
    /// <h4> foo</h4>
    int g3;

    /// <h4>
    /// foo
    /// </h4>
    int g4;

    /// <p>
    /// foo
    /// </p>
    int g5;

    /// <ul>
    /// <li>
    /// foo
    /// </li>
    /// </ul>
    int g6;

    /** <h4> foo </h4> */
    int g7;

    /**
     * <h4>
     * foo
     * </h4>
     */
    int g8;

    /// a <h4>
    /// foo
    int g9;

    /// <h4>
    ///
    /// foo
    int g10;
  }
  class M5 {
    /// foo
    ///
    /// <h4> foo</h4>
    int g3;

    /// a <h4> foo</h4>
    int g4;

    /// a
    /// - <h4> foo</h4>
    int g5;

    /// <p> foo
    int g6;

    /// <blockquote> foo
    int g7;

    /// <table> foo
    int g8;

    /// <h4>  <b>foo</b>
    int g9;
  }
}
