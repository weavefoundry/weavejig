package pmd;

import org.apache.commons.logging.Log;
import org.apache.commons.logging.LogFactory;
import org.slf4j.Logger;

/** Probes for the rules ProperLogger and MoreThanOneLogger. */
class Loggers {
  private static final Log LOG = LogFactory.getLog(Loggers.class);
}

class Proper1 {
  private static final Log LOG = Foo.getLog(Proper1.class);
}

class Proper2 {
  private static final Log LOG = Foo.getLog(A.class);
}

class Proper3 {
  private static final Log LOG = LogFactory.getLog(x.Proper3.class);
}

class Proper4 {
  private static final Log LOG = new Foo(Proper4.class);
}

class Proper5 {
  private static final Log LOG = LogFactory.getLog(Proper5.class).foo(A.class);
}

class Proper6 {
  private static final Log LOG = LogFactory.getLog(Proper6.class, A.class);
}

class Proper7 {
  private static final Log LOG = LogFactory.getLog("a", A.class);
}

enum Proper8 {
  X;
  private static final Log LOG = LogFactory.getLog(A.class);
}

class Proper11 {
  private static final Log LOG = (LogFactory.getLog(A.class));
}

class Proper12 {
  private static final Log LOG = b ? LogFactory.getLog(A.class) : null;
}

class Proper13 {
  private static final Log LOG = (Log) (Object) f(LogFactory.getLog(A.class));
}

interface Proper14 {
  private static final Log LOG = LogFactory.getLog(Proper14.class);
}

interface Proper15 {
  static final Log LOG = LogFactory.getLog(Proper15.class);
}

class Proper16 {
  private final Log log = LogFactory.getLog(A.class);
}

class Proper17 {
  private final Log log = LogFactory.getLog(Proper17.class);
}

class Proper18 {
  private final Log log = LogFactory.getLog("a");
}

class Proper19 {
  private final Log log = foo;
}

class Proper20 {
  private final Log log;

  Proper20(Log l) {
    this.log = l;
  }

  Proper20(int x) {
    log = f();
  }
}

class Proper21 {
  private final Log log;

  Proper21(Log l) {
    this.log = f(l);
  }
}

class Proper22 {
  private final Log log;

  Proper22(Log l) {
    this(l, 1);
  }

  Proper22(Log l, int i) {
    log = l;
  }
}

class Proper23 {
  private final Log log;

  Proper23(int l) {
    this.log = f(l);
  }
}

class Proper24 {
  private final Log log;

  {
    this.log = f(l);
  }
}

class Proper25 {
  private final Log log;

  Proper25(Foo a, Log b) {
    if (a != null) {
      this.log = b;
    }
  }
}

class Proper26 {
  private final Log log;

  Proper26(Foo a) {
    this.log = a;
  }
}

class Proper27 {
  private final Log log;

  Proper27(Foo a) {
    this.log = a.log();
  }
}

class Proper28 {
  private final Log log;

  Proper28(Foo a) {
    log = LogFactory.getLog(getClass());
  }
}

class Proper29 {
  private static final Log LOG = LogFactory.getLog(int.class);
}

class Proper30 {
  private static final Log LOG = LogFactory.getLog(Proper30[].class);
}

class Proper31 {
  @Foo private static final Log LOG = LogFactory.getLog(Proper31.class);
}

class Proper32 {
  private static final transient Log LOG = LogFactory.getLog(Proper32.class);
}

class Proper33 {
  private static final Log log = LogFactory.getLog(Proper33.class);
}

class Proper34 {
  private final Log log;

  Proper34(Log log) {
    log = log;
  }
}

class Proper36 {
  private static final Log LOG = LogFactory.getLog(Q.class).foo(Proper36.class);
}

class Proper37 {
  private final transient Log log;

  Proper37(Foo log) {
    this.log = log;
  }
}

class Proper38 {
  private final Log log;

  Proper38(Foo log) {
    Object x =
        new Object() {
          void f() {
            Proper38.this.log = log;
          }
        };
  }
}

class Proper39 {
  private final Log log;

  Proper39(Foo log) {
    Proper39.this.log = log;
  }
}

class Proper40 {
  private final Log log;

  Proper40(Foo q) {
    this.log = (Log) q;
  }
}

class Proper41 {
  private final Log log;

  Proper41(Foo q) {
    this.log = (q);
  }
}

class Proper42 {
  private final Log log;

  Proper42(Foo q) {
    this.log = b ? q : null;
  }
}

class Proper43 {
  private final Log log;

  Proper43(Foo q) {
    other.log = q;
  }
}

class Proper44 {
  private Log log;

  Proper44(Log log) {
    this.log = log;
  }
}

class Proper45 {
  private final Log log;

  Proper45(Foo log) {
    this.log += log;
  }
}

class More {
  Logger a;
}

class More2 {
  Logger a;
  Logger b;

  void f() {
    Logger x;
    Logger y;
  }
}

class More3 {
  Logger a;
  Object o =
      new Object() {
        Logger b;
        Logger c;
      };
}

class More4 {
  Logger a, b;
}

class More5 {
  Logger[] a;
  Logger b;
  Logger[] d;
}

class More6 {
  Logger a;
  java.util.logging.Logger b;
}

class More7 {
  Logger a;
  org.apache.log4j.Logger b;
}

class More8 {
  Logger a;
  org.apache.logging.log4j.Logger b;
}

class More9 {
  Logger a;
  org.apache.commons.logging.Log b;
}

class More10 {
  Logger a;
  foo.Logger b;
}

class More11 {
  void f() {
    Logger a;
    Logger b;
  }
}

class More12 {
  void f(Logger a, Logger b) {}
}

class More13 {
  Logger a;

  void f(Logger a, Logger b) {
    Logger d;
  }
}

class More14 {
  Supplier<Logger> a;
  Supplier<Logger> b;
}

interface More15 {
  Logger a = null;
  Logger b = null;
}

enum More16 {
  X;
  Logger a;
  Logger b;
}

record More17(Logger a, Logger b) {}

record More18(Logger a) {
  static Logger b;
}

class More19 {
  static class Q {
    Logger a;
  }

  Logger b;

  static class R {
    Logger c;
  }
}

class More20 {
  org.apache.logging.log4j.Logger a;
  org.apache.logging.log4j.Logger b;
}

class More21 {
  java.util.logging.Logger a;
  java.util.logging.Logger b;
}

class More22 {
  org.apache.commons.logging.Log a;
  org.apache.commons.logging.Log b;
}

class More23 {
  org.apache.log4j.Logger a;
  org.apache.log4j.Logger b;
}

class More24 {
  java.lang.System.Logger a;
  java.lang.System.Logger b;
}

class More25 {
  Logger a;
  Logger b;
  Logger c;
}

class More26 {
  ch.qos.logback.classic.Logger a;
  ch.qos.logback.classic.Logger b;
}
