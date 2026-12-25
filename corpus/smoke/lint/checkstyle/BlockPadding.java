package com.example.smoke.lint.checkstyle;
class BlockPadding {
  int a;
}
class A1 {

  int a;

}
class A2 {


  int a;


}
class A3 { }
class A4 {
}
class A5 {

}
class A6 {


}
class A7 { int a; }
class A8 { int a;

}
class A9 {

  int a; }
class B1 {
  // x

  int a;

  // x
}
class B2 {

  // x
  int a;
  // x

}
class B3
{

  int a;

}
class B4 { // x

  int a;

  /* x */ }
class B5 {
  /* x */

  int a;

  /** x */
}
class B6 {

  /** x */
  int a;
  ;

}
class B7 {

  /* x
   */

  int a;

  /* x
   */

}
interface C1 {
  int a();
}
@interface C2 {
  int a();
}
enum C3 {
  A, B {
    int x;
  }, C {

    int x;

  }
}
enum C4 {

  A;

}
enum C5 {

  A

}
record C6(int a) {
  int x() { return 1; }
}
class C7 {
  
  int a;
	
  }
class C8 { /* x */

  int a;

  /* y */ }
class C9 { int a;
  int b; }
class D1 {
  void m() {
    if (x) {
      a();
    }
  }
  Object o = new Object() {
    int a;
  };
  int[] x = {
    1
  };
  static {
    a();
  }
  { a(); }
  int s = switch (x) {
    case 1 -> 2;
  };
}
class D2 {

}

class D3 {

  int a;
  // x
  
  // y

}
class D4 {} class D5 { int a; } class D6 {
}
