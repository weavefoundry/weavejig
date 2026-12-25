class A {
  /**
   * foo
   *
   * <p-foo>f
   *
   * <p:foo>f
   *
   * <p.x>f
   *
   * <p,>f
   */
  int a;

  /**
   * foo <p_x> f
   *
   * <pé>f
   *
   * <p"a">f
   *
   * <p= >f
   */
  int a;

  /**
   * foo <br>
   * x <br>
   * x <br//>
   * x <br /a>
   * x
   */
  int a;

  /**
   * foo
   *
   * <p>x
   *
   * <p>x
   *
   * <p//>x
   *
   * <p /a>x
   */
  int a;

  /**
   * foo
   *
   * <pre) d> x   y </pre) f>
   *
   * x y
   */
  int a;

  /** foo <code) d> x   y </code) f> x y */
  int a;

  /** foo <code) d> x   y </code f> x y </code> d e */
  int a;

  /** foo <code> x   y </code) f> x y </code> d e */
  int a;

  /** foo <code> x   y </code) f x   y </code> d e */
  int a;

  /** foo <code> x   y </code, <code> f x y </code> d e */
  int a;

  /** foo <code, x   y </code> f x   y </code> d e */
  int a;

  /** foo <code, x   y <code> f x   y </code> d e */
  int a;

  /** foo <em>a b </code> f x y </em> d e */
  int a;

  /** foo a b </code> f x y d e */
  int a;

  /**
   * foo a b </pre>
   *
   * f x y d e
   */
  int a;

  /**
   * foo a b </table>
   *
   * f x y d e
   */
  int a;

  /** foo <code>a   b </pre> f x </code> y d e */
  int a;

  /** foo <code>a   b <pre> f x </code> y d e */
  int a;

  /**
   * foo
   *
   * <pre>a   b <code> f x </pre>
   *
   * y d e
   */
  int a;

  /**
   * foo
   *
   * <pre>a   b <table> f x </pre>
   *
   * y d e
   */
  int a;

  /**
   * foo
   *
   * <pre>a   b </code> f x </pre>
   *
   * y d e
   */
  int a;

  /**
   * foo
   *
   * <table>a   b </pre> f x </table>
   *
   * y d e
   */
  int a;

  /** foo <code>a   b <!-- </code> --> f x </code> y d e */
  int a;

  /** foo <code>a   b {@code </code>} f x </code> y d e */
  int a;

  /**
   * foo
   * <!-- a   b <code>  -->
   * f x y d e
   */
  int a;

  /**
   * foo
   * <!-- a   b {@code  -->
   * f x y d e
   */
  int a;

  /** foo {@code b <!-- } --> f x y d e */
  int a;

  /** foo < code> a </code > f x y d e */
  int a;

  /** foo   <code>  a  </ code > f x    y d   e */
  int a;

  /** foo   <code  a  </code > f x    y d   e */
  int a;

  /** foo   <code/>  a  <code /> f x    y d   e */
  int a;

  /** foo   <pre/>  a  f x    y d   e */
  int a;

  /** foo   <table/>  a  f x    y d   e */
  int a;

  /** foo   <table />  a  f x    y d   e */
  int a;
}
