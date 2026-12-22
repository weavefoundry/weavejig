// header


// two blanks, comment, package
package layout.blank;


// two blanks, comment, import
import java.util.List;


/** Two blanks, javadoc, public class. */
public class CommentTargets {

  int base;


  // nested class
  class N1 { }


  // public nested class
  public class N2 { }


  // annotated nested class
  @Deprecated
  class N3 { }


  // public method
  public void m1() { }


  // generic method
  <T> void m2() { }


  // constructor
  CommentTargets() { }


  // public constructor
  public CommentTargets(int a) { }


  // static init
  static { }


  // instance init
  { }


  // interface
  interface N4 { }


  // enum
  enum N5 {


    // constant
    A,


    // constant 2
    B
  }


  // record
  record N6() {


    // compact
    N6 { }
  }


  // annotation type
  @interface N7 { }


  // static nested
  static class N8 { }


  // field with modifier
  private int f1;


  // annotated field
  @Deprecated int f2;

  void inside() {
    int a;

    // one blank, comment, one blank

    int b;

    /* one blank, comment, one blank */

    int c;
    // x

    // y

    int d;
  }
}


// two blanks, comment, final class
final class T2 { }


// two blanks, comment, annotated class
@Deprecated
class T3 { }


// two blanks, comment, interface
interface T4 { }


// two blanks, comment, enum
enum T5 { A }


// two blanks, comment, record
record T6() { }


// two blanks, comment, annotation type
@interface T7 { }


// two blanks, comment, class after annotation type
class T8 { }
