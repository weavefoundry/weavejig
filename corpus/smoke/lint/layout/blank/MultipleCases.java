package layout.blank;


// o: comment after package and two blanks
import java.util.List;
import java.util.Map;


// k: comment after imports and two blanks
class MultipleCases {
  int a;


  // b: two blanks, comment, member
  int b;

  // c: blank, comment, two blanks, member


  int c;


  // d: two blanks, comment, blank, member

  int d;


  // e: two blanks, comment, two blanks, member


  int e;


  // f: two blanks, comment, blank, comment, member

  // f2
  int f;

  void g() { }


  /** h: two blanks, javadoc, method. */
  void h() { }

  /** i: blank, javadoc, two blanks, method. */


  void i() { }


  /* j: block */ void j() { }


  @Deprecated
  void k() { }

  @Deprecated


  void l() { }

  void body() {
    String s = """
        a


        b
        """;
    /* block


       comment */
    int x; // trailing


    // comment


    // comment 2
    int y;
    if (x > 0) {


      y++;


    }
    foo(1,


        2);
  }

  void foo(int a, int b) { }

  class Inner {


    // g: brace, two blanks, comment, member
    int g;


  }

  class Inner2 {
    void m() { }


  }

  class Inner3 {
    int v;


    // i: last member, two blanks, comment, brace
  }

  class Inner4 {
    void m() { }

    // j: last member, blank, comment, two blanks, brace


  }

  class Inner5 {
    void m() { }


    // comment


  }
  class Inner6 {
    static { }


  }
  class Inner7 {
    Inner7() { }


  }
  class Inner8 {
    class Deep { }


  }
  enum Inner9 {
    A,
    B


  }
  enum Inner10 {
    A,
    B;


  }
  int last;


}


// m: class, two blanks, comment, class
class Second { }

// n: class, blank, comment, two blanks, class


class Third { }


class Fourth { }


// q: at the end


