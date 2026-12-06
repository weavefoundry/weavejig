package com.example.smoke.lint.pmd;

import java.io.BufferedInputStream;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.Reader;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;

class Plain extends Object {}

class Qualified extends java.lang.Object implements Runnable {
  public void run() {}
}

class Loops {
  void run(boolean b, float limit) {
    for (; b; ) {
      b = false;
    }
    for (;;) {
      break;
    }
    for (int i = 0; b; ) {
      b = false;
    }
    for (; b; b = !b) {}
    for (float f = 0; f < limit; f++) {}
    for (double d = 0; d < limit; d++) {}
    for (int i = 0, j = 1; i < limit; i++) {}
    float g;
    for (g = 0; g < limit; g++) {}
    for (final float h = 0; h < limit; ) {}
    for (Float k = 0f; k < limit; k++) {}
    for (float m = 0, n = 1; m < n; m++) {}
  }
}

class Conversions {
  String run(int i, long l, double d) {
    String a = new Integer(i).toString();
    String b = new Long(l).toString();
    String c = Integer.valueOf(i).toString();
    String e = new Double(d).toString();
    String f = new Integer(i).toString().trim();
    String g = new StringBuilder().toString();
    String h = new Boolean(true).toString();
    String k = new Character('c').toString();
    String m = new java.lang.Short((short) 1).toString();
    String n = new Float(1f).toString();
    String o = new Byte((byte) 1).toString();
    int p = new Integer(i).hashCode();
    return a + b + c + e + f + g + h + k + m + n + o + p;
  }
}

class NullChecks {
  boolean run(String a, String b, Object c) {
    if (a != null && b.equals(a)) {
      return true;
    }
    if (a != null && a.equals(b)) {
      return true;
    }
    if (null != a && b.equals(a)) {
      return true;
    }
    if (a != null && "x".equals(a)) {
      return true;
    }
    if (a != null && c != null && c.equals(a)) {
      return true;
    }
    if (a != null && b != null && b.equals(a)) {
      return true;
    }
    if (a == null || b.equals(a)) {
      return true;
    }
    boolean d = a != null && b.equals(a);
    return a != null && this.name().equals(a);
  }

  String name() { return ""; }
}

class Threads extends Thread {
  void run(Thread t, Runnable r, Threads own, Object o) {
    t.run();
    r.run();
    own.run();
    new Thread().run();
    new Thread(r).run();
    new Threads().run();
    ((Thread) o).run();
    this.run();
    run();
    super.run();
    Thread.currentThread().run();
    t.start();
    Thread u = new Thread();
    u.run();
    var v = new Thread();
    v.run();
    field.run();
    other.run();
  }
  Thread field;
  Runnable other;
}

class Results {
  void run(ResultSet rs, Statement st, java.sql.ResultSet q) throws SQLException {
    rs.next();
    if (rs.next()) {}
    boolean b = rs.next();
    while (rs.next()) {}
    rs.previous();
    rs.first();
    rs.last();
    rs.close();
    rs.absolute(1);
    rs.relative(1);
    q.next();
    st.executeQuery("x").next();
    ResultSet local = st.executeQuery("x");
    local.next();
    var v = st.executeQuery("x");
    v.next();
    field.next();
    unknown().next();
    Runnable r = () -> rs.next();
    java.util.function.Supplier<Boolean> s = () -> rs.next();
    for (; ; rs.next()) {}
    assert rs.next();
    b = b ? rs.next() : rs.last();
    (rs).last();
  }
  ResultSet field;
  ResultSet unknown() { return null; }
}

class Skips {
  void run(InputStream in, FileInputStream file, BufferedInputStream buf, Reader reader, Own own) throws IOException {
    in.skip(1);
    file.skip(1);
    buf.skip(1L);
    reader.skip(1);
    own.skip(1);
    long n = in.skip(1);
    if (in.skip(1) > 0) {}
    while (in.skip(1) > 0) {}
    in.skipNBytes(1);
    new FileInputStream("x").skip(1);
    System.in.skip(1);
    field.skip(1);
    in.skip(n);
    Runnable r = () -> { try { in.skip(1); } catch (IOException e) {} };
    in.read();
    java.util.function.LongSupplier s = () -> 1;
  }
  InputStream field;
}

class Own extends InputStream {
  public int read() { return 0; }
  void run() throws IOException {
    skip(1);
    this.skip(1);
    super.skip(1);
  }
}

class Lazy {
  private Object plain;
  private volatile Object safe;
  private static Object shared;

  Object plain() {
    if (plain == null) {
      synchronized (this) {
        if (plain == null) {
          plain = new Object();
        }
      }
    }
    return plain;
  }

  Object safe() {
    if (safe == null) {
      synchronized (this) {
        if (safe == null) {
          safe = new Object();
        }
      }
    }
    return safe;
  }

  static Object shared() {
    if (shared == null) {
      synchronized (Lazy.class) {
        if (shared == null) {
          shared = new Object();
        }
      }
    }
    return shared;
  }

  Object local() {
    Object result = plain;
    if (result == null) {
      synchronized (this) {
        result = plain;
        if (result == null) {
          plain = result = new Object();
        }
      }
    }
    return result;
  }

  Object unsynchronized() {
    if (plain == null) {
      if (plain == null) {
        plain = new Object();
      }
    }
    return plain;
  }

  Object once() {
    if (plain == null) {
      synchronized (this) {
        plain = new Object();
      }
    }
    return plain;
  }

  Object reversed() {
    if (null == plain) {
      synchronized (this) {
        if (null == plain) {
          plain = new Object();
        }
      }
    }
    return plain;
  }

  void noReturn() {
    if (plain == null) {
      synchronized (this) {
        if (plain == null) {
          plain = new Object();
        }
      }
    }
  }
}
