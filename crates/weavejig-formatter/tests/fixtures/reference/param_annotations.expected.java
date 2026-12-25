class Fixture {
  class U {
    int a = - ~7,
        b = - ~7,
        c = + -i,
        d = ~+1,
        e = -(-1),
        f = -(int) -1,
        g = - -i,
        h = - + - ~-1,
        j = !-x,
        k = - ++i,
        l = ~--i,
        m = -i--,
        n = - !b;

    enum A {}

    enum B {}

    enum C {
      ;
      int x;
    }

    enum D {
      /* c */
    }

    enum E {
      /* c */
    }

    enum F { // c
    }

    enum G {
      ;
      int x;
    }

    enum J {
      A,
      ;
    }

    enum K {
      A;
    }

    @interface L {}

    class M {}

    int[] n = {,};
    int[] o = {,};
    int[] p = new int[] {,};

    @B({,})
    int q;

    int[][] r = {{,}, {}};
  }

  class A {
    void f() {
      for (@A int i = 0; i < 1; i++) {}
      for (@A @B int i = 0; i < 1; i++) {}
      for (@A("x") int i = 0; i < 1; i++) {}
      for (@A @B("x") int i = 0; i < 1; i++) {}
      for (@A @B("x") int i : x) {}
      for (@A("x") int i : x) {}
      for (final @A("x") int i : x) {}
      try (@A("x")
          X x = y) {
      } catch (
          @A("x")
          E e) {
      }
      try (@A X x = y) {
      } catch (@A @B E e) {
      }
      try (@A
          @B("x")
          X x = y) {
      } catch (
          @A
          @B("x")
          E e) {
      }
      try (@A
              @B("x")
              X x = y;
          @A("x")
              Y z = y) {
      } catch (final @A("x") E e) {
      }
      x = (@A int a) -> a;
      x =
          (@A("x")
              int a) -> a;
      x = (@A @B int a) -> a;
      x =
          (@A
              @B("x")
              int a) -> a;
      x =
          (@A
              @B("x")
              int a,
              int b) -> a;
      x =
          (int b,
              @A("x")
              int a) -> a;
      x =
          (int b,
              @A("x")
              int a,
              int c) -> {
            a();
          };
      x =
          (int b,
              @A({})
              int a) -> a;
      x =
          (int b,
              @A(1)
              int a) -> a;
      x =
          (int b,
              @A(b = 1)
              int a) -> a;
      x = (int b, @A int a) -> a;
      foo(
          (int b,
              @A("x")
              int a) -> a);
      if (x instanceof @A("x") Foo f) {}
      if (x instanceof @A @B("x") Foo f) {}
      if (x instanceof Foo(@A("x") int a, @A int b)) {}
    }

    void g(@A("x") int a) {}

    void g(int b, @A("x") int a) {}

    void g(int b, @A @B("x") int a) {}

    A(int b, @A("x") int a) {}

    record R(int b, @A("x") int a) {}

    record S(@A @B("x") int a) {}
  }

  class A2 {
    void f() {
      for (@A int i = 0, j = 1; i < 1; i++) {}
      for (final @A("x") int i = 0, j = 1; i < 1; i++) {}
      for (@A("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") int iiiiiiiiiiiiiiiiii = 0;
          iiiiiiiiiiiiiiiiii < 11111;
          iiiiiiiiiiiiiiiiii++) {}
      try {
      } catch (
          @A("x")
          final E e) {
      }
      try {
      } catch (@A("x") E | F e) {
      }
      try {
      } catch (@A @B E | F e) {
      }
      x =
          (@A("x")
              final int a) -> a;
      x = (final @A("x") int a) -> a;
      x =
          (@C
              final @A("x") int a) -> a;
      x =
          (@A("x")
              final @B int a,
              @B final int b) -> a;
      x =
          (@A("x")
              var a,
              @B var b) -> {
            foo();
          };
      foo(
          1,
          (@A("x")
              var a,
              @B var b) -> {
            foo();
          });
      foo(
          (@A("x")
              var a,
              @B var b) -> {
            foo();
          });
      foo(
          (@A("x")
              var a,
              @B var b) -> foo());
    }
  }
}
