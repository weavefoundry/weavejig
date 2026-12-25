package a;
import java.io.*;
class My extends RuntimeException { }
class My2 extends IOException { }
class My3 extends Unknown { }
class My4 extends Error { }
class UncheckedInSignatures<T extends RuntimeException, U extends Exception> {
  void a() throws RuntimeException { }
  void b() throws IllegalArgumentException, IOException, Error, OutOfMemoryError { }
  void c() throws My, My2, My3, My4 { }
  UncheckedInSignatures() throws java.lang.IllegalStateException { }
  void d() throws T, U, Throwable, Exception { }
  <X extends IllegalStateException> void e() throws X { }
  void f() throws Unknown, UncheckedIOException, @A RuntimeException { }
  void g(Runnable r) throws ArithmeticException { }
  private static void h() throws NullPointerException { }
  @Override public void i() throws NullPointerException { }
}
interface UncI { void a() throws RuntimeException; }
