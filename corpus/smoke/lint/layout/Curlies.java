package layout;

import java.util.function.*;

class Curlies
{
  int field;
}
class Cur1 {
  int field; }
class Cur2 { int field; }
class Cur3 { }
class Cur4 {}
class Cur5
    extends Object
{
}
class Cur6 extends Object
    implements Runnable {
  public void run() { } }
interface CurI
{ void m(); }
enum CurE
{
  A { void m() { } },
  B
  {
    void m() { }
  },
  C {
    void m() { } };
  void m() { }
}
enum CurE2 { A, B }
enum CurE3 { A, B;
  int x; }
record CurR(int a)
{
  CurR
  {
  }
  CurR(int a, int b) { this(a); }
}
@interface CurA
{
  int v() default 1; }
class CurBody {
  CurBody()
  {
  }
  CurBody(int a) { }
  CurBody(int a, int b) { int c = a; }
  CurBody(int a,
      int b, int c) {
    int d = a;
  }
  CurBody(int a,
      int b, int c, int d)
  {
  }
  static
  {
    int a = 1;
  }
  static { int b = 1; }
  {
    int c = 1;
  }
  { int d = 1; }
  void m1()
  {
  }
  void m2() { int a = 1; }
  void m3() { int a = 1;
  }
  void m4() {
    int a = 1; }
  void m5() {
  } void m6() {
  }
  void m7() throws
      Exception {
  }
  void m8() throws
      Exception
  {
  }
  @Deprecated void m9() { }
  @Deprecated
  void m10()
  {
  }
  abstract static class Abs { abstract void m(); }
  void stmts(int x, Object o) throws Exception {
    if (x > 0)
    {
      x++;
    }
    else
    {
      x--;
    }
    if (x > 0) {
      x++;
    } else {
      x--;
    }
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    if (x > 0) { x++; } else { x--; }
    if (x > 0) { x++; }
    else { x--; }
    if (x > 0) {
      x++; } else {
      x--; }
    if (x > 0) {
      x++;
    } else if (x < 0) {
      x--;
    }
    else if (x == 0)
    {
    } else { }
    if (x > 0) { } if (x < 0) { }
    if (x > 0
        && x < 3) {
      x++;
    }
    if (x > 0
        && x < 3)
    {
      x++;
    }
    while (x > 0)
    {
      x--;
    }
    while (x > 0) { x--; }
    while (x > 0) {
      x--; }
    for (int i = 0; i < x; i++)
    {
    }
    for (int i = 0; i < x; i++) { x--; }
    for (int i : new int[0]) { x--;
    }
    do
    {
      x--;
    }
    while (x > 0);
    do {
      x--;
    } while (x > 0);
    do { x--; } while (x > 0);
    do {
      x--; } while (x > 0);
    try
    {
      x++;
    }
    catch (RuntimeException e)
    {
      x--;
    }
    finally
    {
      x = 0;
    }
    try {
      x++;
    } catch (RuntimeException e) {
      x--;
    } finally {
      x = 0;
    }
    try { x++; } catch (RuntimeException e) { x--; } finally { x = 0; }
    try { x++; }
    catch (RuntimeException e) { x--; }
    finally { x = 0; }
    try (AutoCloseable c = null)
    {
      x++;
    }
    try (AutoCloseable c = null;
        AutoCloseable d = null) {
      x++;
    } finally { }
    synchronized (o)
    {
      x++;
    }
    synchronized (o) { x++; }
    switch (x)
    {
      case 1:
      {
        x++;
        break;
      }
      case 2: {
        x++;
        break;
      }
      case 3: { x++; break; }
      case 4: {
        x++; }
      case 5: x++; {
        x--;
      }
      default:
      {
        x--;
      }
    }
    switch (x) { case 1: x++; break; default: { x--; } }
    switch (x) {
      case 1 ->
      {
        x++;
      }
      case 2 -> {
        x++;
      }
      case 3 -> { x++; }
      case 4 -> x++;
      default ->
      {
      }
    }
    int y = switch (x)
    {
      case 1 -> { yield 1; }
      default -> {
        yield 2; }
    };
    Runnable r = () ->
    {
      int a = 1;
    };
    Runnable r2 = () -> {
      int a = 1;
    };
    Runnable r3 = () -> { int a = 1; };
    Runnable r4 = () -> { };
    Runnable r5 = () -> {
      int a = 1; };
    BiFunction<Integer, Integer, Integer> f = (a,
        b) -> {
      return a;
    };
    Object an = new Object()
    {
      int a;
    };
    Object an2 = new Object() {
      int a;
    };
    Object an3 = new Object() { int a; };
    Object an4 = new Object() {
      int a; };
    int[] arr = new int[]
    {
      1
    };
    int[] arr2 = { 1,
      2 };
    {
      x++;
    }
    { x++; }
    label:
    {
      x++;
    }
    if (x > 0) { // comment
      x++;
    } // comment
    else { /* c */
      x--;
    } /* c */
    if (x > 0) { x++; } /* c */ else { x--; }
    if (x > 0) {
      x++; /* c */ }
    if (x > 0) {
      x++;
    /* c */ }
    if (x > 0) { x++;
    } else { x--;
    }
    if (x > 0) {
      x++;
    } x--;
    try {
      x++;
    } finally { x--; } x++;
    if (x > 0) {
    }
    else {
    }
    if (x > 0) {} else {}
    try {
    } catch (Exception e) {
    }
    try {}
    catch (Exception e) {}
    while (x > 0) {};
    foo(() -> {
      x(); }, 1);
    foo(() -> {
      x();
    }, 1);
    foo(new Object() {
      int a;
    }, 1);
  }
  void foo(Object o, int i) { } static void x() { }
  void last() {
  }}
