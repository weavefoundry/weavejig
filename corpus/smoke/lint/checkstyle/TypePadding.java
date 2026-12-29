package com.example.smoke.lint.checkstyle;
public class TypePadding {

  int a;
  class C1 {
    int b; class C2 {
      int c;
    }
  }
  class C3 { }
  class C4 {
  }
  class C5 {

  }
  class C6 {
    // c
  }
  class C7 { int x; }
  class C8 {

    int x;
  }
  class C9 {
    int x;

  }
  interface D1 {
    int x = 1; }
  enum D2 {
    A
  }
  enum D3 {
  }
  record D4(int x) {
    void m() { }
  }
  @interface D5 {
    int v();
  }
  void m() {
    class E1 {
      int x;
    }
    new Object() {
      int x;
    };
    record E2() {
      static int x;
    }
  }
  class F1 {
    // c

    int x;

    // d
  }
  class F2 { // c

    int x;
    /* d */

  }
  class F3 {
	
    int x;
  	
  }
  class F4 { int x;

  }
  class F5 {

    int x; }
  class F6 { ; }
  class F7 {
    ;
  }
  Object o = new Object() {
    int x;
  };
  int z;
}
class T1 {
  int x;
}
class T2 { int x; }
enum T3 {
  A;
}
enum T4 { }
interface T5 {
  // c
}
class T6 {

  int x;}
class T7 { // c
}
record T8() {
}
class T9 {
  void m() {
    class U1 {
      int x;
    }
  }

}
class U2
{
  int x;
}
