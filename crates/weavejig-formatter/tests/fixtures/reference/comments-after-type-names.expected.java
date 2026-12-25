interface A // c
 {
  int a();
}

class A // c
 {}

class A // c
 {}

class A // c
 {
  int a;
}

class A // c
extends B {
  int a;
}

class A // c
implements B {
  int a;
}

class A // c
implements B, C {
  int a;
}

class A // c
implements Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        Cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        Dbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb {
  int a;
}

class A // c
extends B implements B, C {
  int a;
}

class A extends B // c
    implements B, C {
  int a;
}

class A
    // c
    implements B, C {
  int a;
}

class A /* c */ implements B, C {
  int a;
}

class A<T> // c
    implements B, C {
  int a;
}

class A<T> // c
{
  int a;
}

class A<T> extends B // c
{
  int a;
}

interface A // c
extends B, C {
  int a();
}

enum A // c
implements B, C {
  a
}

record A(int a) // c
    implements B, C {
  void a() {}
}

class B {
  class A // c
  implements B, C {
    int a;
  }

  class A // c
   {
    int a;
  }

  class A
  // c
  {
    int a;
  }

  class A
      // c
      implements B {
    int a;
  }

  class A // c
  // d
  {
    int a;
  }

  public static class A // c
   {
    int a;
  }

  class A extends C // c
  // d
  {
    int a;
  }
}

enum A {
/* c */
/* d */
}

enum A {

/** c */
}

enum A {
  /* c */
}

enum A {
  /* c */
}

enum A {
// c

}

enum A { // d
// c
}
