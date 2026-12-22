// header
package layout.blank;
import java.util.List;
import java.util.Map;
import static java.util.Collections.emptyList;

import java.util.Set;
class Separators {
  int a;
  int b;

  int c;
  // comment
  int d;
  /** Doc. */
  int e;

  /** Doc. */
  int f;
  /* block */
  int g;
  int h; // trailing
  int i;
  static final int J = 1;
  void m1() { }
  void m2() { }

  void m3() { }
  // comment
  void m4() { }

  // comment
  void m5() { }
  /** Doc. */
  void m6() { }

  /** Doc. */
  void m7() { }
  @Deprecated
  void m8() { }

  @Deprecated
  void m9() {
  }
  int k;
  Separators() { }
  Separators(int a) { }

  Separators(int a, int b) { }
  static { }
  static { }

  static { }
  { }
  { }

  { }
  class In1 { }
  class In2 { }

  class In3 { }
  interface I1 { }
  enum E1 { A }
  enum E2 {
    A,
    B,

    C;
    int x;

    int y;
    void m() { }
  }
  record R1() { }
  record R2(int a) {
    R2 { }
    R2() { this(1); }

    static int s;
    void m() { }
  }
  @interface A1 { }
  @interface A2 {
    int a();
    int b();

    int C = 1;
    int D = 2;
  }
  void m10() { } void m11() { }
  void m12() {
  } void m13() { }
  int l; int n;


  int o;



  void m14() { }
  void m15() {

    int x;


    int y;

  }


  // comment after two blank lines
  void m16() { }

  // comment then blank

  void m17() { }

  /** Doc then blank. */

  void m18() { }
  void m19() { } // trailing
  void m20() { } /* trailing */
  void m21() { }
  /* block then method */ void m22() { }
  void m23() { }

  ;
  void m24() { }
  ;

  void m25() { }
  Object anon = new Object() {
    int x;
    void m() { }
    void n() { }

  };
  void last() { }

}
class Second { }
class Third { }

class Fourth { }
// comment
class Fifth { }

/** Doc. */
class Sixth { }
/** Doc. */
class Seventh { }
interface Eighth { }
enum Ninth { A }
record Tenth() { }
@interface Eleventh { }


class Twelfth { }
