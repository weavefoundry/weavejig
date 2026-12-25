package com.example.smoke.lint.checkstyle;
import java.io.Serial;
import java.util.Map;
import java.util.concurrent.*;
public class LambdasAndResources {
  @interface A { int[] v() default {}; }
  // block lambdas
  Runnable r1 = () -> { foo(); };
  Runnable r2 = () -> { return; };
  Runnable r3 = () -> { };
  Supplier r4 = () -> { return 1; };
  Runnable r5 = () -> {
    foo(); };
  Runnable r6 = () -> {
    foo();
  };
  Runnable r7 = () -> { foo(); foo(); };
  Runnable r8 = () -> { if (q) foo(); };
  Runnable r9 = () -> { throw new X(); };
  Runnable s1 = () -> { int x = 1; };
  Runnable s2 = () -> { x = 1; };
  Runnable s3 = () -> { x++; };
  Runnable s4 = () -> { new X(); };
  Runnable s5 = () -> { /* c */ foo(); };
  Runnable s6 = () -> { foo(); /* c */ };
  Runnable s7 = () ->
      { foo(); };
  Runnable s8 = () -> { foo(); ; };
  Runnable s9 = () -> { foo(1,
          2); };
  Runnable t1 = () -> { { foo(); } };
  Runnable t2 = () -> { foo(() -> { bar(); }); };
  Runnable t3 = () -> { assert q; };
  Runnable t4 = () -> { while (q) foo(); };
  Runnable t6 = (a, b) -> { return a; };
  Runnable t7 = (a,
     b) -> { return a; };
  Runnable t8 = () -> { ; };
  Runnable t9 = () -> { foo(); } ;
  // resources
  void res() {
    try (var a = lock()) { }
    try (var a = lock()) { foo(a); }
    try (var a = lock(); var b = lock(a)) { }
    try (var a = lock()) { } catch (X e) { foo(a); }
    try (var a = lock()) { } finally { foo(a); }
    try (a) { }
    try (this.a) { }
    try (var _ = lock()) { }
    try (AutoCloseable a = lock()) { a.close(); }
    try (AutoCloseable a = lock()) { this.a.close(); }
    try (AutoCloseable a = lock()) { a(); }
    try (AutoCloseable a = lock()) { x.a(); }
    try (AutoCloseable a = lock()) { x.a = 1; }
    try (AutoCloseable a = lock()) { a = 1; }
    try (AutoCloseable a = lock()) { a.x = 1; }
    try (AutoCloseable a = lock()) { int a = 1; }
    try (AutoCloseable a = lock()) { Runnable r = a -> foo(a); }
    try (AutoCloseable a = lock()) { Runnable r = () -> foo(a); }
    try (AutoCloseable a = lock()) { x = a::foo; }
    try (AutoCloseable a = lock()) { new Object() { int a; void m() { foo(a); } }; }
    try (AutoCloseable a = lock()) { new Object() { int a; void m() { foo(this.a); } }; }
    try (AutoCloseable a = lock()) { try (AutoCloseable b = lock()) { foo(a); } }
    try (AutoCloseable a = lock()) { try (a) { } }
    try (AutoCloseable a = lock()) { a[0]++; }
    try (AutoCloseable a = lock()) { a.b c; }
    try (AutoCloseable a = lock()) { new a(); }
    try (AutoCloseable a = lock()) { a: for (;;) break a; }
    try (final AutoCloseable a = lock()) { }
    try (AutoCloseable a = lock()) { @A(v = a) int x; }
    try (AutoCloseable a = lock()) { switch (x) { case a: } }
    try (AutoCloseable a = lock()) { new a.B(); }
    try (AutoCloseable a = lock()) { a.new B(); }
    try (AutoCloseable a = lock(); a) { }
    a.foo();
  }
  // catch getMessage
  void ex() {
    try { } catch (IOException e) { throw new IOException("x" + e.getMessage()); }
    try { } catch (IOException e) { throw new IOException("x" + e.getMessage(), e); }
    try { } catch (IOException e) { throw new RuntimeException("x" + e.getMessage(), e); }
    try { } catch (IOException e) { throw new java.io.IOException("x" + e.getMessage(), e); }
    try { } catch (java.io.IOException e) { throw new IOException("x" + e.getMessage(), e); }
    try { } catch (java.io.IOException e) { throw new java.io.IOException("x" + e.getMessage(), e); }
    try { } catch (IOException | X e) { throw new IOException(e.getMessage(), e); }
    try { } catch (IOException | X e) { throw new X(e.getMessage(), e); }
    try { } catch (IOException e) { throw new IOException(e.getLocalizedMessage()); }
    try { } catch (IOException e) { throw new IOException(foo(e.getMessage())); }
    try { } catch (IOException e) { throw new IOException("x").initCause(e.getMessage()); }
    try { } catch (IOException e) { throw foo(new IOException(e.getMessage())); }
    try { } catch (IOException e) { if (q) { throw new IOException(e.getMessage()); } }
    try { } catch (IOException e) { try { } catch (X f) { throw new IOException(e.getMessage()); } }
    try { } catch (IOException e) { try { } catch (X f) { throw new X(e.getMessage()); } }
    try { } catch (IOException e) { try { } catch (X f) { throw new X(f.getMessage() + e.getMessage()); } }
    try { } catch (IOException e) { foo(() -> { throw new IOException(e.getMessage()); }); }
    try { } catch (IOException e) { IOException f = new IOException(e.getMessage()); throw f; }
    try { } catch (IOException e) { throw new IOException(e.getCause().getMessage()); }
    try { } catch (IOException e) { throw new IOException(x.getMessage()); }
    try { } catch (IOException e) { throw (new IOException(e.getMessage())); }
    try { } catch (IOException e) { throw q ? new IOException(e.getMessage()) : e; }
    try { } catch (IOException e) { throw new IOException(e.getMessage(1)); }
    try { } catch (IOException e) { throw new IOException(e.getMessage().trim()); }
    try { } catch (IOException e) { throw new IOException(getMessage()); }
    try { } catch (IOException e) { throw new IOException(
        e.getMessage()); }
    try { } catch (final IOException e) { throw new IOException(e.getMessage()) { }; }
    try { } catch (IOException e) { throw new IOException<A>(e.getMessage()); }
    try { } catch (IOException e) { throw new IOException(e::getMessage); }
    try { } catch (IOException e) { throw new IOException(e.getMessage() + e.getMessage()); }
  }
}
