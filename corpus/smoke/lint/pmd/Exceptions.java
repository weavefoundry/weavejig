package pmd;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import junit.framework.TestCase;
import org.junit.Before;
import org.junit.Test;
import some.where.Unknown;
import some.where.UnknownTwo;

/** Probes for the rules about exceptions. */
public class Exceptions {

  static class MyError extends Error {}

  static class MyQualifiedError extends java.lang.Error {}

  static class MyThrowable extends Throwable {}

  static class MyQualifiedThrowable extends java.lang.Throwable {}

  static class MyException extends Exception {
    MyException(Throwable cause) {
      super(cause);
    }
  }

  static class Wrapper extends RuntimeException {
    Wrapper(Throwable cause) {
      super(cause);
    }
  }

  void generic() {
    try {
      work();
    } catch (NullPointerException e) {
      work2();
    } catch (RuntimeException e) {
      work2();
    } catch (Exception e) {
      work2();
    } catch (Error e) {
      work2();
    } catch (Throwable e) {
      work2();
    }
    try {
      work();
    } catch (IllegalStateException | java.lang.Exception e) {
      work2();
    }
    try {
      work();
    } catch (
        final RuntimeException
            | Error e) {
      work2();
    }
    try {
      work();
    } catch (IOException e) {
      work2();
    }
  }

  void raw(int a) throws Throwable {
    if (a == 1) {
      throw new RuntimeException("a");
    } else if (a == 2) {
      throw new Exception();
    } else if (a == 3) {
      throw new Error("x");
    } else if (a == 4) {
      throw new Throwable();
    } else if (a == 5) {
      throw new java.lang.RuntimeException();
    } else if (a == 6) {
      throw new IllegalStateException();
    } else if (a == 7) {
      throw new NullPointerException("npe");
    } else if (a == 8) {
      throw new java.lang.NullPointerException();
    }
    RuntimeException kept = new RuntimeException("kept");
    Exception other = new NullPointerException();
    throw kept;
  }

  void declared() throws Exception {}

  void declaredQualified() throws java.lang.Exception {}

  void declaredTwo() throws IOException, Exception {}

  void declaredFine() throws IOException {}

  Exceptions() throws Exception {}

  @Test
  public void testSomething() throws Exception {}

  public void testOther() throws Exception {}

  public void setUp() throws Exception {}

  public void tearDown() throws Exception {}

  void unchecked() throws RuntimeException {}

  void uncheckedSub() throws IllegalArgumentException, IOException {}

  void uncheckedNpe() throws NullPointerException, IllegalStateException {}

  void uncheckedError() throws Error, AssertionError {}

  void uncheckedOwn() throws Wrapper, MyException {}

  void flow() {
    try {
      try {
        work();
      } catch (Exception e) {
        throw new Wrapper(e);
      }
    } catch (Wrapper e) {
      work2();
    }
    try {
      if (hashCode() == 1) {
        throw new IllegalStateException();
      }
      throw new Wrapper(null);
    } catch (RuntimeException e) {
      work2();
    }
    try {
      throw new IllegalStateException();
    } catch (IllegalArgumentException e) {
      work2();
    }
    try {
      Runnable r =
          () -> {
            throw new IllegalStateException();
          };
      new Object() {
        void m() {
          throw new IllegalStateException();
        }
      };
    } catch (IllegalStateException e) {
      work2();
    }
    try {
      work();
    } catch (Exception e) {
      throw new IllegalStateException();
    } finally {
      work2();
    }
  }

  void identical() {
    try {
      work();
    } catch (IllegalArgumentException e) {
      throw e;
    } catch (IllegalStateException e) {
      throw e;
    } catch (RuntimeException ex) {
      throw ex;
    } catch (Exception e) {
      work2();
    } catch (Error e) {
      // differs by comment
      work2();
    }
    try {
      work();
    } catch (IllegalArgumentException e) {
      System.out.println(e.getMessage());
    } catch (IllegalStateException e) {
      System.out.println(e.getMessage() + 1);
    } catch (IOException | InvocationTargetException e) {
      System.out.println(e.getMessage());
    }
  }

  void instance() {
    try {
      work();
    } catch (Exception e) {
      if (e instanceof IOException) {
        work2();
      }
      Object o = e;
      if (o instanceof IOException) {
        work2();
      }
      if (e.getCause() instanceof IOException) {
        work2();
      }
      if ((e) instanceof RuntimeException r) {
        work2();
      }
      Runnable r =
          () -> {
            if (e instanceof Wrapper) {
              work2();
            }
          };
    }
  }

  void print() {
    try {
      work();
    } catch (Exception e) {
      e.printStackTrace();
      e.printStackTrace(System.out);
      e.getCause().printStackTrace();
      printStackTrace();
    }
    new Throwable().printStackTrace();
  }

  void printStackTrace() {}

  void same() throws Exception {
    try {
      work();
    } catch (IllegalStateException e) {
      throw new IllegalStateException(e);
    } catch (IllegalArgumentException e) {
      // why
      throw new IllegalArgumentException(e.getMessage(), e);
    } catch (RuntimeException e) {
      work2();
      throw new RuntimeException(e);
    } catch (IOException e) {
      throw new Wrapper(e);
    } catch (Exception e) {
      throw new Exception();
    }
  }

  void rethrow() throws Exception {
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    } catch (RuntimeException e) {
      work2();
      throw e;
    } catch (IOException e) {
      throw (e);
    } catch (Exception e) {
      throw new Exception(e);
    }
  }

  int inFinally() {
    try {
      work();
    } catch (Exception e) {
      work2();
    } finally {
      if (hashCode() == 2) {
        throw new IllegalStateException();
      }
    }
    try {
      work();
    } finally {
      try {
        throw new IllegalStateException();
      } catch (IllegalStateException e) {
        work2();
      }
      Runnable r =
          () -> {
            throw new IllegalStateException();
          };
    }
    try {
      work();
    } finally {
      if (hashCode() == 3) {
        return 1;
      }
      Runnable r =
          () -> {
            return;
          };
    }
    return 0;
  }

  void work() throws IOException, InvocationTargetException {}

  void work2() {}
}

/** Edges: where each tool reports, and what it makes of classes it does not know. */
class ExceptionsEdges {
  static class Mine extends Unknown {}
  static class Checked extends Exception {}
  static class SubChecked extends Checked {}

  void rethrowSingle() {
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    }
    try {
      work();
    } catch (IllegalStateException e) {
      // comment
      throw e;
    } catch (IllegalArgumentException e) {
      work();
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    } catch (RuntimeException e) {
      work();
    }
    try {
      work();
    } catch (IllegalStateException | IllegalArgumentException e) {
      throw e;
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw (e);
    }
  }

  void fin() {
    try {
      work();
    } finally {
      Runnable r =
          () -> {
            throw new IllegalStateException();
          };
    }
    try {
      work();
    } finally {
      new Object() {
        void m() {
          throw new IllegalStateException();
        }
      };
    }
    try {
      work();
    } finally {
      if (hashCode() == 1) {
        throw new IllegalStateException();
      }
      throw new IllegalArgumentException();
    }
  }

  void flow(RuntimeException param, Unknown unknown) throws Exception {
    try {
      throw new IllegalStateException();
    } catch (Unknown e) {
      work();
    }
    try {
      throw new Unknown();
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw new Unknown();
    } catch (UnknownTwo e) {
      work();
    }
    try {
      throw new Mine();
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw new SubChecked();
    } catch (IllegalStateException e) {
      work();
    } catch (Checked e) {
      work();
    }
    try {
      try {
        throw new IllegalStateException();
      } catch (IllegalStateException e) {
        work();
      }
    } catch (RuntimeException e) {
      work();
    }
    try {
      try {
        throw new IllegalStateException();
      } finally {
        work();
      }
    } catch (RuntimeException e) {
      work();
    }
    try {
      throw param;
    } catch (IllegalStateException e) {
      work();
    } catch (RuntimeException e) {
      work();
    }
    try {
      throw unknown;
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw make();
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw new IOException();
    } catch (IllegalStateException e) {
      work();
    } catch (IOException | IllegalArgumentException e) {
      work();
    }
    try {
      throw new IllegalStateException();
    } catch (Exception e) {
      work();
    } catch (Throwable e) {
      work();
    }
    try {
      work();
    } catch (IllegalStateException e) {
      work();
    } catch (RuntimeException e) {
      throw new IllegalStateException();
    }
    try {
      work();
    } catch (RuntimeException e) {
      throw new IllegalStateException();
    } finally {
      throw new IllegalArgumentException();
    }
  }

  IllegalArgumentException make() {
    return null;
  }

  void decl()
      throws IOException,
          Exception {}

  void decl2()
      throws IOException,
          IllegalStateException {}

  Object raw() {
    work(new RuntimeException());
    if (hashCode() == 1) {
      throw (new RuntimeException());
    }
    if (hashCode() == 2) {
      throw new RuntimeException() {};
    }
    if (hashCode() == 3) {
      throw
          new RuntimeException();
    }
    return new RuntimeException();
  }

  void npe() {
    NullPointerException e = new NullPointerException();
    Exception f = new NullPointerException();
    RuntimeException g;
    g = new NullPointerException();
    if (hashCode() == 1) {
      throw e;
    }
    if (hashCode() == 2) {
      throw g;
    }
    if (hashCode() == 3) {
      throw (new NullPointerException());
    }
    if (hashCode() == 4) {
      throw
          new NullPointerException();
    }
    work(new NullPointerException());
  }

  void inst() {
    try {
      work();
    } catch (RuntimeException inner) {
      boolean b = inner instanceof IllegalStateException;
      boolean c = !(inner instanceof IllegalStateException);
      new Object() {
        boolean m() {
          return inner instanceof IllegalStateException;
        }
      };
    }
  }

  void same() {
    try {
      work();
    } catch (IllegalStateException e) {
      throw new java.lang.IllegalStateException(e);
    } catch (IllegalArgumentException e) {
      throw new IllegalArgumentException(e) {};
    } catch (UnsupportedOperationException | ArithmeticException e) {
      throw new ArithmeticException();
    } catch (RuntimeException e) {
      throw new RuntimeException(
          e);
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw new IllegalStateException("x", e);
    } catch (IllegalArgumentException e) {
      throw new IllegalArgumentException((e));
    } catch (RuntimeException e) {
      {
        throw new RuntimeException(e);
      }
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw new IllegalStateException(e.getMessage());
    } catch (IllegalArgumentException e) {
      throw new IllegalArgumentException(null, e);
    }
  }

  void work(Object... o) {}
}

/** Wrapping and rethrowing what was caught. */
class ExceptionsWrapped {
  void same(String s) {
    try {
      work();
    } catch (IllegalStateException e) {
      throw new IllegalStateException("x");
    } catch (IllegalArgumentException e) {
      throw new IllegalArgumentException(s);
    } catch (UnsupportedOperationException e) {
      throw new UnsupportedOperationException("x" + e);
    } catch (ArithmeticException e) {
      throw new ArithmeticException(e.getMessage().trim());
    } catch (Unknown e) {
      throw new Unknown(e);
    } catch (some.where.UnknownTwo e) {
      throw new UnknownTwo(e);
    } catch (RuntimeException e) {
      throw new RuntimeException(wrap(e));
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw new IllegalStateException(e.getCause());
    } catch (IllegalArgumentException e) {
      throw new IllegalArgumentException(e.toString());
    } catch (RuntimeException e) {
      throw new RuntimeException(String.valueOf(e));
    }
  }

  void rethrow() {
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    } catch (Unknown e) {
      work();
    }
    try {
      work();
    } catch (Unknown e) {
      throw e;
    } catch (IllegalStateException e) {
      work();
    }
    try {
      work();
    } catch (Unknown e) {
      throw e;
    } catch (UnknownTwo e) {
      work();
    }
    try {
      work();
    } catch (Unknown e) {
      throw e;
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    } catch (Exception e) {
      throw e;
    }
    try {
      work();
    } catch (IllegalStateException e) {
      throw e;
    } finally {
      work();
    }
    try {
      work();
    } catch (final IllegalStateException e) {
      { throw e; }
    }
  }
  Object wrap(Object o) { return o; }
  void work() {}
}

/** What a `throw` is known to throw. */
class ExceptionsFlow {
  void flow(Unknown saved, boolean b, IllegalStateException known) throws Throwable {
    try {
      throw new Unknown();
    } catch (Unknown e) {
      throw e;
    } catch (Throwable e) {
      work();
    }
    try {
      throw new Unknown();
    } catch (Unknown e) {
      work();
    }
    try {
      if (b) {
        throw new Unknown(
            "a");
      }
    } catch (Unknown e) {
      work();
      throw e;
    }
    try {
      throw b ? saved : new Unknown();
    } catch (Unknown e) {
      work();
    }
    try {
      throw b ? known : new IllegalStateException();
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw (Unknown) saved;
    } catch (UnknownTwo e) {
      work();
    }
    try {
      throw known.getCause();
    } catch (IllegalStateException e) {
      work();
    } catch (Throwable e) {
      work();
    }
    try {
      throw saved.getCause();
    } catch (IllegalStateException e) {
      work();
    } catch (Throwable e) {
      work();
    }
    try {
      throw new IllegalStateException();
    } catch (IllegalStateException e) {
      throw e;
    } catch (RuntimeException e) {
      work();
    }
    try {
      throw new IllegalStateException();
    } catch (IllegalStateException e) {
      throw new RuntimeException(e);
    }
    try {
      throw this.field;
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw field;
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw other();
    } catch (IllegalStateException e) {
      work();
    }
    try {
      throw this.make();
    } catch (IllegalStateException e) {
      work();
    }
  }
  IllegalArgumentException field;
  IllegalArgumentException make() { return null; }
  void work() {}
}

/** JUnit 3 calls `test` methods, `setUp` and `tearDown`. */
class ExceptionsJUnit3 extends TestCase {
  public void testA() throws Exception {}
  void testPackagePrivate() throws Exception {}
  public int testReturns() throws Exception { return 1; }
  public void testWithParam(int a) throws Exception {}
  public static void testStatic() throws Exception {}
  public void setUp() throws Exception {}
  protected void tearDown() throws Exception {}
  public void helper() throws Exception {}
  private void testPrivate() throws Exception {}
  ExceptionsJUnit3() throws Exception {}
  static class Inner {
    public void testInner() throws Exception {}
  }
  static class InnerCase extends TestCase {
    public void testInner() throws Exception {}
  }
}
class ExceptionsJUnit3Indirect extends ExceptionsJUnit3 {
  ExceptionsJUnit3Indirect() throws Exception {}
  public void testB() throws Exception {}
}
class ExceptionsJUnit3Qualified extends junit.framework.TestCase {
  public void testB() throws Exception {}
}

/** JUnit 4 calls annotated methods. */
class ExceptionsJUnit4 {
  @Test public void a() throws Exception {}
  @Before public void b() throws Exception {}
  @org.junit.After public void c() throws Exception {}
  @Deprecated public void d() throws Exception {}
  @Override public String toString() throws Exception { return ""; }
  public void helper() throws Exception {}
}
