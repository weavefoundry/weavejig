package layout;

import java.util.*;

@SuppressWarnings( "x" )
class Padding extends Base {
  @SuppressWarnings("x") int a;
  @Deprecated( ) int b;
  Padding( int x ) { this( x, 1 ); }
  Padding (int x, int y) { super (x); }
  Padding(long x) { super( x ); }
  Padding() { this (1) ; }
  void m ( int x ) { }
  void n(int x ) { }
  void o( int x) { }
  void p(
      int x
  ) { }
  void q
      (int x) { }
  void calls(Object o, int x) {
    m( 1 ); m(2 ); m( 3); m (4); m
        (5); m(
        6
    ); this.m ( 7 ); Padding.super.toString ();
    new Padding( 1 ); new Padding (2); new Padding
        (3); o = new int[ 3 ]; new Padding(1) { }; new Padding (1) { };
    String s = ( String ) o; s = (String ) o; s = ( String) o; s = (String) o;
    int y = ( x + 1 ) * (x - 1 ) * ( x) * ((x)) * ( (x) ) * (int) ( x ) * ( (int) x );
    if ( x > 0 ) { } if (x > 0 ) { } if ( x > 0) { }
    while ( x > 0 ) { } do { } while ( x > 0 );
    for ( int i = 0; i < 1; i++ ) { }
    for ( ; ; ) { }
    for (; ; ) { }
    for ( ;;) { }
    for (;; ) { }
    for (int i = 0; i < 1; ) { }
    for (int i = 0; i < 1;) { }
    for (int i = 0; i < 1;
        ) { }
    for (
        ; x < 1; x++) { }
    for ( String t : new String[0] ) { }
    switch ( x ) { default: }
    synchronized ( this ) { }
    try ( AutoCloseable c = null ) { } catch ( Exception e ) { }
    try ( AutoCloseable c = null; ) { } catch (Exception e) { }
    try (AutoCloseable c = null; AutoCloseable d = null ) { } catch (Exception e) { }
    Runnable r = ( ) -> { }; java.util.function.IntBinaryOperator f = ( p, q ) -> p; java.util.function.IntUnaryOperator g = ( p ) -> p;
    int z = switch ( x ) { case 1 -> ( 2 ); default -> 3; };
    Object w = x > 0 ? ( o ) : ( s ); w = ( o ).toString( ); w = o.equals( ( s ) );
    if (o instanceof Point( int px, int py )) { }
    if (o instanceof Point (int px, int py)) { }
    assert ( x > 0 ) : ( "m" );
    return;
  }
  enum E { A( 1 ), B (2), C(3), D
      (4), F; E(int x) { } E( ) { } }
  @interface An { int v( ) default ( 1 ); int w () default 2; }
  record Point( int x, int y ) { }
  record Other (int x) { Other { } }
  int f(int x) { return ( x ); }
  void generic() { Collections.<String>emptyList ( ); Collections.<String>emptyList( ); }
}
class Base { Base(Object o) { } }
