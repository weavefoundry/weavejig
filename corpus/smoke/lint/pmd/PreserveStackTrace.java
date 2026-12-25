package pmd;

import java.io.IOException;

/** Probes for the rule PreserveStackTrace. */
class PreserveStackTrace {
  Exception fld;
  String sfld;
  static final String CONST = "a";
  Unknown ufld;
  Object ofld;

  void m(Exception p) throws Exception {
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getMessage());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getMessage(), e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getCause());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", e.getCause());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getLocalizedMessage());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.toString());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a" + e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a" + e.getMessage());
    }
    try {
      f();
    } catch (IOException e) {
      throw e;
    }
    try {
      f();
    } catch (IOException e) {
      throw (RuntimeException) e.getCause();
    }
    try {
      f();
    } catch (IOException e) {
      throw (RuntimeException) new RuntimeException("a").initCause(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a").initCause(e);
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.initCause(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r;
      r = new RuntimeException("a");
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.addSuppressed(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      throw wrap(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw wrap("a");
    }
    try {
      f();
    } catch (IOException e) {
      throw wrap(e.getMessage());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(wrap(e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(String.valueOf(e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", new Exception(e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", new Exception("b"));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException((Throwable) e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(b ? e : null);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", e = null);
    }
    try {
      f();
    } catch (IOException e) {
      if (b) {
        throw new RuntimeException("a");
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } catch (IOException e2) {
        throw new RuntimeException(e);
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } catch (IOException e2) {
        throw new RuntimeException(e2);
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } catch (IOException e2) {
        throw new RuntimeException("a");
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } finally {
        throw new RuntimeException("a");
      }
    }
    try {
      f();
    } catch (IOException e) {
      Runnable r =
          () -> {
            throw new RuntimeException("a");
          };
    }
    try {
      f();
    } catch (IOException e) {
      new Object() {
        void q() {
          throw new RuntimeException("a");
        }
      };
    }
    try {
      f();
    } catch (IOException e) {
      throw new AssertionError();
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a") {};
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t = e;
      throw new RuntimeException(t);
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t = e.getCause();
      throw new RuntimeException(t);
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t = e.getCause() == null ? e : e.getCause();
      throw new RuntimeException(t);
    }
    try {
      f();
    } catch (IOException ignored) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException expected) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException _) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException e) {
      throw field;
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", e.fillInStackTrace());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getErrors());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.x);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", (Exception) e.getCause());
    }
    try {
      f();
    } catch (java.lang.reflect.InvocationTargetException e) {
      throw new RuntimeException(e.getCause());
    }
    try {
      f();
    } catch (java.lang.reflect.InvocationTargetException e) {
      throw new RuntimeException(e.getTargetException());
    }
    try {
      f();
    } catch (java.lang.reflect.InvocationTargetException e) {
      throw e.getTargetException();
    }
    try {
      f();
    } catch (java.util.concurrent.ExecutionException e) {
      throw new RuntimeException(e.getCause());
    }
    try {
      f();
    } catch (java.util.concurrent.ExecutionException e) {
      throw e.getCause();
    }
    try {
      f();
    } catch (java.util.concurrent.ExecutionException e) {
      throw wrap(e.getCause());
    }
    try {
      f();
    } catch (NumberFormatException e) {
      throw new IllegalArgumentException(e.getMessage());
    }
    try {
      f();
    } catch (IOException e) {
      throw Foo.builder().cause(e).build();
    }
    try {
      f();
    } catch (IOException e) {
      throw Foo.builder().message("a").build();
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo.Bar(1, "a", e, 2);
    }
    try {
      f();
    } catch (IOException e) {
      log(e);
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException e) {
      throw b ? new RuntimeException("a") : new RuntimeException(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw (b ? new RuntimeException("a") : new RuntimeException("b"));
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = wrap("a");
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = b ? new RuntimeException("a") : null;
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.setCause(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      g(r, e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.setStackTrace(e.getStackTrace());
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a").setStackTrace(e.getStackTrace());
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", (e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(Arrays.asList(e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(new Throwable[] {e});
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a" + wrap(e));
    }
    try {
      f();
    } catch (IOException e) {
      switch (n) {
        case 1:
          throw new RuntimeException("a");
        default:
          throw new RuntimeException(e);
      }
    }
    try {
      f();
    } catch (IOException e) {
      String s = e.getMessage();
      throw new RuntimeException(s);
    }
    try {
      f();
    } catch (IOException e) {
      String s = "" + e;
      throw new RuntimeException(s);
    }
    try {
      f();
    } catch (IOException e) {
      throw Status.X.withCause(e).asException();
    }
    try {
      f();
    } catch (IOException e) {
      throw Status.X.asException();
    }
    try {
      f();
    } catch (IOException ignore) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException ignored2) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException ignoredE) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException unused) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (IOException __) {
      throw new RuntimeException("a");
    }
    try {
      f();
    } catch (InvocationTargetException e) {
      throw new RuntimeException(e.getCause());
    }
    try {
      f();
    } catch (InvocationTargetException | IOException e) {
      throw new RuntimeException(e.getCause());
    }
    try {
      f();
    } catch (PrivilegedActionException e) {
      throw new RuntimeException(e.getException());
    }
    try {
      f();
    } catch (java.security.PrivilegedActionException e) {
      throw new RuntimeException(e.getException());
    }
    try {
      f();
    } catch (java.lang.reflect.InvocationTargetException e) {
      Throwable t = e.getCause();
      throw new RuntimeException(t);
    }
    try {
      f();
    } catch (java.lang.reflect.InvocationTargetException e) {
      throw new RuntimeException(e.getMessage());
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      f();
      throw (RuntimeException) r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r = new RuntimeException(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException(e);
      r = new RuntimeException("a");
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = null;
      if (b) r = new RuntimeException(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = null;
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r;
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", param);
    }
    try {
      f();
    } catch (IOException e) {
      throw param;
    }
    try {
      f();
    } catch (IOException e) {
      throw this.field;
    }
    try {
      f();
    } catch (IOException e) {
      throw supplier.get();
    }
    try {
      f();
    } catch (IOException e) {
      throw get();
    }
    try {
      f();
    } catch (IOException e) {
      throw e.wrap();
    }
    try {
      f();
    } catch (IOException e) {
      throw e.wrap(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw e.unwrap().foo(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(f(g(e)));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(f(e.getMessage()));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a" + f(e), null);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(() -> e);
    }
    try {
      f();
    } catch (IOException e) {
      throw e = new IOException("a");
    }
    try {
      f();
    } catch (IOException e) {
      e = new IOException("a");
      throw e;
    }
    try {
      f();
    } catch (IOException e) {
      this.x = e;
      throw new RuntimeException(this.x);
    }
    try {
      f();
    } catch (IOException e) {
      x = e;
      throw new RuntimeException(x);
    }
    try {
      f();
    } catch (IOException e) {
      IOException y = e;
      IOException z = y;
      throw z;
    }
    try {
      f();
    } catch (IOException e) {
      IOException y = f(e);
      throw new RuntimeException(y);
    }
    try {
      f();
    } catch (IOException e) {
      throw switch (n) {
        default -> new RuntimeException(e);
      };
    }
    try {
      f();
    } catch (IOException e) {
      throw switch (n) {
        default -> new RuntimeException("a");
      };
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.foo().initCause(e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      if (b) {
        r.initCause(e);
      }
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.initCause(e.getCause());
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException("a");
      r.add(1, e);
      throw r;
    }
    try {
      f();
    } catch (IOException e) {
      class L {
        void f() {
          throw new RuntimeException("a");
        }
      }
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", ((e)));
    }
    try {
      f();
    } catch (IOException e) {
      throw (e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getStackTrace());
    }
    try {
      f();
    } catch (IOException e) {
      throw wrap(e).getCause();
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e).getCause();
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException("a", Throwables.getRootCause(e));
    }
    try {
      f();
    } catch (IOException e) {
      throw new RuntimeException(e.getSuppressed()[0]);
    }
    try {
      f();
    } catch (IOException e) {
      throw errors[0];
    }
    try {
      f();
    } catch (IOException e) {
      sneaky(e);
    }
    try {
      f();
    } catch (IOException e) {
      RuntimeException r = new RuntimeException(e);
      throw r.foo();
    }
    try {
      f();
    } catch (IOException e) {
      Builder b = new Builder();
      b.cause(e);
      throw b.build();
    }
    try {
      f();
    } catch (IOException e) {
      Builder b = new Builder();
      throw b.build();
    }
    try {
      f();
    } catch (IOException e) {
      for (Throwable t : e.getSuppressed()) {
        throw t;
      }
    }
    try {
      f();
    } catch (IOException e) {
      for (Throwable t = e; ; ) {
        throw t;
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } catch (Exception e2) {
        e2.addSuppressed(e);
        throw e2;
      }
    }
    try {
      f();
    } catch (IOException e) {
      try {
        f();
      } catch (Exception e2) {
        e.addSuppressed(e2);
        throw e;
      }
    }
    RuntimeException out = new RuntimeException("a");
    try {
      f();
    } catch (IOException e) {
      throw out;
    }
    try {
      f();
    } catch (IOException e) {
      Supplier s =
          () -> {
            try {
            } catch (Foo x) {
              throw e;
            }
          };
    }
    try {
      f();
    } catch (IOException e) {
      throw foo.bar(1).baz();
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(1).with(e);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(1) {
        {
          initCause(e);
        }
      };
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(p);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo("a" + p, x);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo("a", x);
    }
    try {
      f();
    } catch (IOException e) {
      String msg = "a";
      throw new Foo(msg);
    }
    try {
      f();
    } catch (IOException e) {
      String msg = "a";
      throw new Foo(msg, field);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(Const.A);
    }
    try {
      f();
    } catch (IOException e) {
      throw outer.new Foo("a");
    }
    try {
      f();
    } catch (IOException e) {
      throw e.new Foo("a");
    }
    try {
      f();
    } catch (IOException e) {
      int n = 1;
      throw new Foo(n);
    }
    f(q -> {
      try {
        f();
      } catch (IOException e) {
        throw new Foo(q);
      }
    });
    for (String s : ss) {
      try {
        f();
      } catch (IOException e) {
        throw new Foo(s);
      }
    }
    for (int i = 0; ; ) {
      try {
        f();
      } catch (IOException e) {
        throw new Foo(i);
      }
    }
    String before = "x";
    try {
      f();
    } catch (IOException e) {
      throw new Foo(before);
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t;
      if (b) {
        t = e;
      } else {
        t = e.getCause();
      }
      throw new Foo(t);
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t = e;
      while (t.getCause() != null) {
        t = t.getCause();
      }
      throw new Foo(t);
    }
    try {
      f();
    } catch (IOException e) {
      Throwable t = e.getCause();
      if (t instanceof Foo) {
        throw (Foo) t;
      }
      throw new Foo(e);
    }
    if (p instanceof String q2) {
      try {
        f();
      } catch (IOException e) {
        throw new Foo(q2);
      }
    }
  }

  void n(Exception p, String s, Unknown u, Object o, RuntimeException q) throws Exception {
    try {
      f();
    } catch (IOException e) {
      throw new Foo(p);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(s);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(u);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(o);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(fld);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(sfld);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(CONST);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(ufld);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(ofld);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(unknown);
    }
    try {
      f();
    } catch (IOException e) {
      throw q;
    }
    try {
      f();
    } catch (IOException e) {
      throw fld;
    }
    try {
      f();
    } catch (IOException e) {
      throw unknown;
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(UNKNOWN);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(PreserveStackTrace.CONST);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo(this.fld);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo("a" + unknown);
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo("a", unknown.foo());
    }
    try {
      f();
    } catch (IOException e) {
      throw new Foo("a", foo(unknown));
    }
    try {
      f();
    } catch (IOException e) {
      if (e.getCause() instanceof Foo) {
        throw (Foo) e.getCause();
      }
      throw e;
    }
  }
}
