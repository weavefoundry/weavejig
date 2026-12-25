package pmd;

import java.io.*;
import java.sql.*;
import java.util.concurrent.*;
import java.util.zip.ZipFile;

/** Probes for the rule UseTryWithResources. */
class TryWithResources1 {
  InputStream fld;
  Foo foo;
  TryWithResources1 self;
  Cl cl;
  Cl2 cl2;
  Closeable c1;
  AutoCloseable c2;
  Connection con;
  Statement st;
  ResultSet rs;
  Lock lock;
  ExecutorService ex;
  java.util.Scanner sc;
  ZipFile zf;
  PrintStream ps;
  HttpClient hc;
  Sub sub;

  class Cl implements Closeable {
    public void close() {}
  }

  class Cl2 {
    public void close() {}
  }

  class Sub extends Cl {}

  void a1(InputStream in) {
    try {
      f();
    } finally {
      in.close();
    }
  }

  void a2(InputStream in) {
    try {
      f();
    } catch (E e) {
      in.close();
    }
  }

  void a3(InputStream in) {
    try {
      f();
    } finally {
      if (in != null) {
        in.close();
      }
    }
  }

  void a4(InputStream in) {
    try {
      f();
    } finally {
      try {
        in.close();
      } catch (E e) {
      }
    }
  }

  void a5() {
    try {
      f();
    } finally {
      fld.close();
    }
  }

  void a6() {
    try {
      f();
    } finally {
      this.fld.close();
    }
  }

  void a7() {
    try {
      f();
    } finally {
      foo.close();
    }
  }

  void a8() {
    try {
      f();
    } finally {
      self.close();
    }
  }

  void a9() {
    try {
      f();
    } finally {
      cl.close();
    }
  }

  void a10() {
    try {
      f();
    } finally {
      cl2.close();
    }
  }

  void a11() {
    try {
      f();
    } finally {
      c1.close();
      c2.close();
    }
  }

  void a12() {
    try {
      f();
    } finally {
      con.close();
    }
  }

  void a13() {
    try {
      f();
    } finally {
      st.close();
      rs.close();
    }
  }

  void a14() {
    try {
      f();
    } finally {
      sc.close();
      zf.close();
      ps.close();
    }
  }

  void a15() {
    try {
      f();
    } finally {
      lock.close();
    }
  }

  void a16() {
    try {
      f();
    } finally {
      close();
    }
  }

  void a17() {
    try {
      f();
    } finally {
      ex.close();
    }
  }

  void a18() {
    try {
      f();
    } finally {
      IOUtils.close(fld);
    }
  }

  void a19() {
    try {
      f();
    } finally {
      IOUtils.closeQuietly(fld);
    }
  }

  void a20() {
    try {
      f();
    } finally {
      IOUtils.close(foo);
    }
  }

  void a21() {
    try {
      f();
    } finally {
      close(fld);
    }
  }

  void a22() {
    try {
      f();
    } finally {
      closeQuietly(fld);
    }
  }

  void a23() {
    try {
      f();
    } finally {
      fld.close(1);
    }
  }

  void a24() {
    try {
      f();
    } finally {
      Runnable r = () -> fld.close();
    }
  }

  void a25() {
    try {
      f();
    } finally {
      new Object() {
        void m() {
          fld.close();
        }
      };
    }
  }

  void a26() {
    try (InputStream i = g()) {
      f();
    } finally {
      fld.close();
    }
  }

  void a27() {
    try {
      f();
    } catch (E e) {
    } finally {
      fld.close();
    }
  }

  void a28() {
    InputStream in = null;
    try {
      in = g();
    } finally {
      in.close();
    }
  }

  void a29() {
    InputStream in = null;
    try {
      in = g();
      in = h();
    } finally {
      in.close();
    }
  }

  void a30() {
    InputStream in = g();
    try {
      f();
    } finally {
      in.close();
    }
  }

  void a31() {
    InputStream in = g();
    in = h();
    try {
      f();
    } finally {
      in.close();
    }
  }

  void a32() {
    final InputStream in = g();
    try {
      f(in);
    } finally {
      in.close();
    }
  }

  void a33() {
    try {
      f();
    } finally {
      g().close();
    }
  }

  void a34() {
    try {
      f();
    } finally {
      new FileInputStream("a").close();
    }
  }

  void a35() {
    try {
      f();
    } finally {
      fld.flush();
    }
  }

  void a36() {
    try {
      f();
    } finally {
      try {
        g();
      } finally {
        fld.close();
      }
    }
  }

  void a37() {
    try {
      f();
    } finally {
      foo.fld.close();
    }
  }

  void a38() {
    var in = new FileInputStream("a");
    try {
      f();
    } finally {
      in.close();
    }
  }

  void a39() {
    var in = g();
    try {
      f();
    } finally {
      in.close();
    }
  }

  void a40() {
    try {
      f();
    } finally {
      sub.close();
    }
  }

  void a41() {
    try {
      f();
    } finally {
      closer.close();
    }
  }

  void a42() {
    InputStream[] is = null;
    try {
      f();
    } finally {
      is[0].close();
      for (InputStream i : is) i.close();
    }
  }

  void a43() {
    try {
      f();
    } finally {
      ((InputStream) foo).close();
    }
  }

  void a44() {
    try {
      f();
    } finally {
      (fld).close();
    }
  }

  void a45() {
    try {
      f();
    } finally {
      IOUtils.close(fld, 1);
    }
  }

  void a46() {
    try {
      f();
    } finally {
      IOUtils.close();
    }
  }

  void a47() {
    try {
      f();
    } finally {
      java.io.InputStream z = null;
      z.close();
    }
  }

  <T extends Closeable> void a48(T t, Class<? extends Closeable> c) {
    try {
      f();
    } finally {
      t.close();
    }
  }

  void a49() {
    try {
      f();
    } finally {
      super.close();
    }
  }

  void a50() {
    try {
      f();
    } finally {
      IOUtils.close(cl);
    }
  }

  void a51() {
    try {
      f();
    } finally {
      TryWithResources1.super.close();
      this.close();
    }
  }

  void a52(InputStream in) throws Exception {
    in.mark(1);
    try {
      in = g();
    } finally {
      in.close();
    }
  }

  void a53(InputStream in) throws Exception {
    try {
      f();
    } finally {
      f(in::close);
    }
  }
}

class TryWithResources2 extends java.io.InputStream {
  void a49() {
    try {
      f();
    } finally {
      super.close();
    }
  }

  void a51() {
    try {
      f();
    } finally {
      this.close();
    }
  }

  void a52() {
    try {
      f();
    } finally {
      close();
    }
  }

  void a53(TryWithResources2 t) {
    try {
      f();
    } finally {
      t.close();
    }
  }
}

interface Mine extends AutoCloseable {}

class TryWithResources3 {
  Mine m;
  UnknownThing u;
  DataInputStream d;
  Reader r;

  void a1() {
    try {
      f();
    } finally {
      m.close();
    }
  }

  void a2() {
    try {
      f();
    } finally {
      u.close();
    }
  }

  void a3() {
    try {
      f();
    } finally {
      d.close();
    }
  }

  void a4() {
    try {
      f();
    } finally {
      r.close();
    }
  }
}
