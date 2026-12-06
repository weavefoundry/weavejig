package com.example.smoke.lint.pmd;

import java.io.IOException;
import java.io.InputStream;
import java.sql.*;
import java.util.zip.GZIPInputStream;

class Results2 {
  boolean run(ResultSet rs, boolean x, PreparedStatement ps) throws SQLException {
    if (!rs.next()) {}
    if (rs.next() && x) {}
    if (x) {
      rs.next();
    }
    while (x) {
      rs.next();
    }
    do {} while (rs.next());
    for (; rs.next(); ) {}
    int a = rs.next() ? 1 : 2;
    use(rs.next());
    x = rs.next();
    boolean b = !rs.next();
    boolean c = (rs.next());
    try (ResultSet inner = ps.executeQuery()) {
      inner.next();
    }
    ps.getResultSet().next();
    ps.getGeneratedKeys().next();
    switch (a) {
      case 1:
        rs.next();
        break;
      default:
        break;
    }
    if (x)
      rs.next();
    else
      rs.last();
    while (x)
      rs.next();
    synchronized (this) {
      rs.next();
    }
    try {
      rs.next();
    } finally {
      rs.first();
    }
    return rs.next();
  }

  void use(boolean b) {}

  boolean arrow(ResultSet rs) throws SQLException {
    if (rs == null) {
      return false;
    } else {
      rs.next();
    }
    if (rs.isClosed()) {
      rs.next();
    }
    return !rs.next();
  }
}

class Skips2 extends GZIPInputStream {
  Skips2(InputStream in) throws IOException {
    super(in);
  }

  void run(InputStream in, GZIPInputStream gz, java.io.FilterInputStream f, Skips2 own, java.io.DataInputStream data, java.io.RandomAccessFile raf, java.io.ObjectInputStream ois) throws IOException {
    gz.skip(1);
    f.skip(1);
    own.skip(1);
    skip(2);
    data.skip(1);
    data.skipBytes(1);
    raf.skipBytes(1);
    ois.skip(1);
    getIn().skip(1);
    if (in != null) in.skip(1);
    for (int i = 0; i < 2; in.skip(1)) {}
    try (InputStream t = in) {
      t.skip(1);
    }
  }

  InputStream getIn() { return null; }

  void floats(float limit) {
    float g = 0;
    for (; g < limit; g++) {}
    for (int i = 0; i < 3; g += 1) {}
    for (g = 0, limit = 1; g < limit; ) {}
  }
}
