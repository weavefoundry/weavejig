package pmd;

import org.apache.commons.logging.Log;
import org.apache.commons.logging.LogFactory;

/** Probes for the rule UseExceptionLoggingectExceptionLogging. */
class ExceptionLogging {
  private static final Log _LOG = LogFactory.getLog(ExceptionLogging.class);
  private static final org.slf4j.Logger S = null;
  Log log2;

  void m(Exception p, Object o, String s, Throwable t) {
    try {
      f();
    } catch (Exception e) {
      _LOG.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(e, e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error("a", e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error("a" + e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(e.getMessage());
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(e.getMessage(), e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error();
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.warn(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.info(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.debug(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.trace(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.fatal(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.foo(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.isDebugEnabled(e);
    }
    try {
      f();
    } catch (Exception e) {
      S.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      log2.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      this.log2.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      ExceptionLogging._LOG.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      unknown.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      getLog().error(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(p);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(o);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error((Object) e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error((e));
    }
    try {
      f();
    } catch (Exception e) {
      if (o != null) {
        _LOG.error(e);
      }
    }
    try {
      f();
    } catch (Exception e) {
      Runnable r = () -> _LOG.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      Exception x = e;
      _LOG.error(x);
    }
    try {
      f();
    } catch (Exception e) {
      try {
        f();
      } catch (IOException e2) {
        _LOG.error(e);
      }
    }
    try {
      f();
    } catch (Exception e) {
      try {
        f();
      } catch (IOException e2) {
        _LOG.error(e2);
      }
    }
    try {
      f();
    } catch (Exception e) {
      return _LOG.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(e.getCause());
    }
    try {
      f();
    } catch (Exception e) {
      _LOG.error(new RuntimeException(e));
    }
    try {
      f();
    } catch (Exception e) {
      LogFactory.getLog("x").error(e);
    }
    _LOG.error(p);
    _LOG.error(t);
    Log log = null;
    try {
      f();
    } catch (Exception e) {
      log.error(e);
    }
    try {
      f();
    } catch (Exception e) {
      g(log.error(e));
    }
    try {
      f();
    } catch (Unknown e) {
      log.error(e);
    }
    try {
      f();
    } catch (Unknown e) {
      new Object() {
        void k() {
          log.error(e);
        }
      };
    }
  }

  void more(Exception q) {
    Log log = null;
    try {
    } catch (Exception e) {
      log.error(String.valueOf(e));
    }
    try {
    } catch (Exception e) {
      log.error(f(e));
    }
    try {
    } catch (Exception e) {
      log.error(e.foo(e));
    }
    try {
    } catch (Exception e) {
      log.error(g().foo(e.getMessage()));
    }
    try {
    } catch (Exception e) {
      log.error(e.msg);
    }
    try {
    } catch (Exception e) {
      log.error(e.getCause().getMessage());
    }
    try {
    } catch (Exception e) {
      log.error(b ? e : null);
    }
    try {
    } catch (Exception e) {
      log.error(b ? e.getMessage() : null);
    }
    try {
    } catch (Exception e) {
      log.error((e.getMessage()));
    }
    try {
    } catch (Exception e) {
      log.error((Object) e.getMessage());
    }
    try {
    } catch (Exception e) {
      log.error(e::foo);
    }
    try {
    } catch (Exception e) {
      log.error(() -> e);
    }
    try {
    } catch (Exception e) {
      log.error("x: " + f(q) + e.getMessage().foo());
    }
    try {
    } catch (Exception e) {
      log.error(e[0]);
    }
    try {
    } catch (Exception e) {
      log.error("" + q);
    }
    try {
    } catch (Exception e) {
      log.error(e.toString() + "a");
    }
    try {
    } catch (Exception e) {
      log.error(String.format("a %s", e.getMessage()));
    }
    try {
    } catch (Exception e) {
      log.error(
          new Object() {
            void e() {
              f(e);
            }
          });
    }
    try {
    } catch (Exception e) {
      log.error(this.e);
    }
    try {
    } catch (Exception e) {
      log.error("" + this.e);
    }
    try {
    } catch (Exception e) {
      log.error("" + e.e);
    }
    try {
    } catch (Exception e) {
      log.error("" + x.e);
    }
    try {
    } catch (Exception e) {
      log.error("" + e());
    }
    try {
    } catch (Exception e) {
      bar().log.error(e);
    }
    try {
    } catch (Exception e) {
      log.error(e);
    }
    try {
    } finally {
      log.error(e);
    }
  }
}
