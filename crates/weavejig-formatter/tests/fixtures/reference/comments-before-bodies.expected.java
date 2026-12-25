class A {
  A(int a)
        // c
      {
    a();
  }

  A(int a) throws B
        // c
      {
    a();
  }

  A(int a)
      // c
      throws B {
    a();
  }

  void a() // c
      {
    a();
  }

  void a() /* c */ {
    a();
  }

  void a()
        /* c */
      {
    a();
  }

  void a()
        // c
        // d
      {
    a();
  }

  void a()
        // c
      {}

  <T> void a()
        // c
      {
    a();
  }

  int aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(
      int aaaaaaaaaaaaaaaaaaaaa, int bbbbbbbbbbbbbbbbbbb)
        // c
      {
    a();
  }

  void a() {
    if (a)
    // c
    {
      a();
    }
    for (; ; )
    // c
    {
      a();
    }
    while (a)
    // c
    {
      a();
    }
    try
    // c
    {
      a();
    }
    // d
    catch (A a)
    // c
    {
      a();
    }
    // d
    finally
    // c
    {
      a();
    }
    do
    // c
    {
      a();
    }
    // d
    while (a);
    if (a) {
      a();
    }
    // c
    else
    // d
    {
      a();
    }
    switch (a)
    // c
    {
      case 1:
    }
    synchronized (a)
    // c
    {
      a();
    }
    a =
        () ->
        // c
        {
          a();
        };
    new A()
    // c
    {
      int a;
    };
  }

  static
  // c
  {
    a();
  }

  @interface B
  // c
  {
    int a();
  }
}

class A
// c
{
  int a;
}

class A // c
 {
  int a;
}

class A extends B // c
{
  int a;
}

class A extends B
// c
{
  int a;
}

class A<T>
// c
{
  int a;
}

interface A
// c
{
  int a();
}

enum A
// c
{
  a
}

enum A // c
{
  a
}

enum A implements B // c
{
  a
}

record A() // c
{}

record A(int a)
// c
{}

@interface A // c
{}

class A
/* c */
{
  int a;
}

class A /* c */ {
  int a;
}

class A /* c */ {
  int a;
}

enum A {
// c
}

enum A {
/* c */
}

enum A {
/* c */ }

enum A { // c
}

class B {
  enum A {
  // c
  }

  enum A {

  // c

  // d
  }

  enum A {
  // c
  }

  class A {
    // c
  }

  @interface A {
    // c
  }

  interface A {
    // c
  }

  record A() {
    // c
  }
}
