public enum A {
  B,
  C
}

enum A {
  B,
  C
}

enum A implements C {
  B,
  C
}

enum A {
  ;

  int a;
}

public class A {

  int a;
}

class A<B> {

  int a;
}

final class A {

  int a;
}

@B
class A {
  int a;
}

@B
class A {
  int a;
}

@B
final class A {

  int a;
}

public interface A {

  int a();
}

public static @interface A {

  int a = 1;
}

public record A(int a) {

  static int a;
}

public record A() {

  static int a;
}

public class A {

  // a
  int a;
}

public class A {

  /** a */
  int a;
}

public class A {

  void a() {}
}

public class A {

  int a;
}

public class A {

  // a
  int a;
}

class B {
  public class A {

    int a;
  }

  void f() {
    final class A {

      int a;
    }
  }
}

enum A {
  ;

  int a;
}

enum A {
  ;

  int a;
}

enum A {
  ;
  int a;
}

enum A {
  B,
  ;

  int a;
}

enum A {
  B,
  ;

  int a;
}

enum A {
  B,
  ;
  int a;
}

enum A {
  B;

  int a;
}

enum A {
  B;

  int a;
}

enum A {
  B;
  int a;
}

enum A {
  B, // c
  ;

  int a;
}

enum A {
  B,

  // c
  ;

  int a;
}

enum A {
  B,
  C,
  D
}

enum A {
  B,
  C,
  D,
}

enum A {
  B,
}

enum A {
  B;

  void f() {}
}

enum A {
  B; // c
  int f, g;
}

enum A {
  B; // c

  int f;
}

enum A {
  B;
  int f, g;
}

enum A {
  ;
  int f, g;
}

enum A {
  ;

  void f() {}
}

enum A {
  ;

  void f() {}
}

enum A {
  ;

  // c
  void f() {}
}

enum A {
  ;

  /** c */
  int f;
}

enum A {
  ;

  static {
  }
}

enum A {
  ;

  A() {}
}

enum A {
  ;

  class A {}
}

enum A {}

class A {

  int a, b;

  int c;

  int d, e;
}

class A {
  void f() {}

  int a, b;

  void f() {}

  static {
  }

  int a, b;
  int c, d;
  int c, d;
}

class A {

  int a, b;
}

enum A {
  ;

  void f() {}
}

enum A {
  ;
  int b;
}

enum A {
  ;

  /** a */
  int b, c;
}

enum A {
  ;
  @A int b, c;
}
