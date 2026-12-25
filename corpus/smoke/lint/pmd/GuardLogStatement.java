package pmd;

import static java.util.logging.Level.FINE;

import java.util.logging.Level;
import org.slf4j.Logger;

/** Probes for the rule GuardLogStatement. */
class GuardLogStatement {
  private static final Logger LOG = LoggerFactory.getLogger(GuardLogStatement.class);
  private static final int K = 3;
  private static final String S = "a" + K;
  static final String T = f();
  final String u = "u";
  java.util.logging.Logger jul;

  void m(String a, int b, Exception e) {
    final String loc = "loc";
    String eff = "eff";
    LOG.debug(
        """
        a\
        """
            + a);
    LOG.debug(String.format("a %s", a));
    LOG.debug("a {}", -b);
    LOG.debug("a {}", -1);
    LOG.debug("a {}", n);
    LOG.debug("a {}", (a));
    LOG.debug("a {}", (a + b));
    LOG.debug("a {}", other.f.g);
    LOG.debug("a {}", other.f.g());
    LOG.debug("a {}", x = true);
    LOG.debug("a {}", b++);
    LOG.debug("a" + "b" + S);
    LOG.debug("a" + T);
    LOG.debug("a" + u);
    LOG.debug("a" + loc);
    LOG.debug("a" + eff);
    LOG.debug("a" + 1);
    LOG.debug("a" + GuardLogStatement.S);
    LOG.debug("a {}", a + a);
    LOG.debug("a {}", b * 2);
    LOG.debug("a {}", 1 + 2);
    LOG.debug("a {}", new int[0]);
    LOG.debug(
        "a {}",
        switch (b) {
          default -> a;
        });
    LOG.debug(marker, "a" + a);
    LOG.debug(getMarker(), "a");
    LOG.atDebug().log("a" + a);
    LOG.debug("a", a, b, e);
    LOG.debug();
    LOG.debug("a {}", int.class);
    LOG.debug("a {}", super.toString());
    LOG.debug("a {}", (Object) "a");
    LOG.debug("a {}", !b);
    LOG.debug("a {}", GuardLogStatement.this);
    LOG.debug("a {}", arr[f()]);
    LOG.debug("a {}", f().x);
    LOG.debug("a {}", (Supplier<String>) () -> a);
    LOG.debug(cond ? "a" : "b");
    LOG.debug("a".concat("b"));
    jul.log(Level.FINE, "a" + a);
    jul.log(Level.FINE, "a");
    jul.log(Level.FINE, "a", a.b());
    jul.log(Level.CONFIG, "a" + a);
    jul.log(Level.INFO, "a" + a);
    jul.log(Level.WARNING, "a" + a);
    jul.log(Level.SEVERE, "a" + a);
    jul.log(Level.FINER, "a" + a);
    jul.log(Level.ALL, "a" + a);
    jul.log(level, "a" + a);
    jul.log(Level.FINE, () -> "a" + a);
    jul.log(Level.FINE, a.b(), e);
    jul.logp(Level.FINE, "a", "b", "a" + a);
    if (jul.isLoggable(Level.FINE)) {
      jul.fine("a" + a);
      jul.log(Level.FINE, "a" + a);
      jul.finer("a" + a);
      jul.log(Level.INFO, "a" + a);
    }
    if (jul.isLoggable(Level.INFO)) {
      jul.info("a" + a);
      jul.log(Level.INFO, "a" + a);
    }
    if (jul.isLoggable(level)) {
      jul.info("a" + a);
      jul.log(Level.INFO, "a" + a);
    }
    if (LOG.isDebugEnabled(marker)) {
      LOG.debug("a" + a);
    }
    if (LOG.isEnabled(Level.DEBUG)) {
      LOG.debug("a" + a);
    }
    if (LOG.isFatalEnabled()) {
      LOG.error("a" + a);
    }
    if (LOG.isDebugEnabled() == true) {
      LOG.debug("a" + a);
    }
    if (f(LOG.isDebugEnabled())) {
      LOG.debug("a" + a);
    }
    if (isLog() && (b || LOG.isDebugEnabled())) {
      LOG.debug("a" + a);
    }
    switch (b) {
      case 1:
        LOG.debug("a" + a);
        break;
    }
    Runnable r = () -> LOG.debug("a" + a);
    if (LOG.isDebugEnabled()) {
      Runnable s = () -> LOG.debug("a" + a);
      new Object() {
        void q() {
          LOG.debug("a" + a);
        }
      };
    }
    for (; ; ) {
      if (LOG.isDebugEnabled()) {
        return;
      }
      LOG.debug("a" + a);
    }
  }

  void n(String a) {
    if (!LOG.isDebugEnabled()) {
      return;
    }
    LOG.debug("a" + a);
  }

  void o(String a) {
    if (!LOG.isDebugEnabled()) return;
    LOG.debug("a" + a);
    LOG.info("a" + a);
  }

  void p(String a) {
    if (!LOG.isDebugEnabled()) {
      f();
      return;
    }
    LOG.debug("a" + a);
  }

  void q(String a) {
    if (LOG.isDebugEnabled()) {
      return;
    }
    LOG.debug("a" + a);
  }

  void r(String a) {
    f();
    if (!LOG.isDebugEnabled()) {
      return;
    }
    f();
    LOG.debug("a" + a);
  }

  void s(String a) {
    if (!LOG.isDebugEnabled()) {
      throw e;
    }
    LOG.debug("a" + a);
  }

  void t(String a) {
    if (!LOG.isDebugEnabled() || a == null) {
      return;
    }
    LOG.debug("a" + a);
  }

  void u(String a) {
    if (a != null) {
      if (!LOG.isDebugEnabled()) {
        return;
      }
      LOG.debug("a" + a);
    }
  }

  void v(String a) {
    if (!LOG.isDebugEnabled()) {
      return;
    }
    if (a != null) {
      LOG.debug("a" + a);
    }
  }

  void w(String a) {
    if (a != null) {
      if (!LOG.isDebugEnabled()) {
        return;
      }
    }
    LOG.debug("a" + a);
  }

  void mm(String a, int b) {
    jul.log(FINE, "a" + a);
    jul.log(Level.FINE, "a" + a);
    if (jul.isLoggable(FINE)) {
      jul.log(FINE, "a" + a);
      jul.fine("a" + a);
    }
    if (LOG.isDebugEnab()) {
      LOG.debug("a" + a);
    }
    if (LOG.isDebugEnabledFor()) {
      LOG.debug("a" + a);
    }
    if (LOG.debug()) {
      LOG.debug("a" + a);
    }
    if (LOG.isDebugEnabledX) {
      LOG.debug("a" + a);
    }
    if (LOG.isDebugEnabled) {
      LOG.debug("a" + a);
    }
    if (debug) {
      LOG.debug("a" + a);
    }
    if (DEBUG) {
      LOG.debug("a" + a);
    }
    if (LOG.isDebug(b)) {
      LOG.debug("a" + a);
    }
    if (LOG.isTrace()) {
      LOG.trace("a" + a);
    }
    if (LOG.isLogDebugEnabled()) {
      LOG.debug("a" + a);
    }
    if (LOG.isLoggable(b, Level.FINE)) {
      LOG.fine("a" + a);
    }
    if (LOG.isLoggable(Level.FINE, b)) {
      LOG.fine("a" + a);
    }
    if (LOG.isLogg(Level.FINE)) {
      LOG.fine("a" + a);
    }
    if (LOG.isEnabledFor(Level.DEBUG)) {
      LOG.debug("a" + a);
    }
    if (!(LOG.isDebugEnabled())) {
      return;
    }
    LOG.debug("a" + a);
  }

  void nn() {
    if (!LOG.isDebug()) return;
    LOG.debug("a" + a);
  }

  void n1() {
    if (LOG.isDebugEnabled() == false) return;
    LOG.debug("a" + a);
  }

  void n2() {
    if (!LOG.isDebugEnabled()) return;
    else f();
    LOG.debug("a" + a);
  }

  void n3() {
    if (!LOG.isDebugEnabled()) {
    } else {
      return;
    }
    LOG.debug("a" + a);
  }

  void n4() {
    for (; ; ) {
      if (!LOG.isDebugEnabled()) continue;
      LOG.debug("a" + a);
    }
  }

  void n5() {
    for (; ; ) {
      if (!LOG.isDebugEnabled()) {
        break;
      }
      LOG.debug("a" + a);
    }
  }

  void n6() {
    {
      if (!LOG.isDebugEnabled()) {
        return;
      }
    }
    LOG.debug("a" + a);
  }

  void n7() {
    if (!LOG.isDebugEnabled()) {
      return;
    }
    Runnable r =
        () -> {
          LOG.debug("a" + a);
        };
    new Object() {
      void f() {
        LOG.debug("a" + a);
      }
    };
  }

  void n8() {
    if (!LOG.isDebugEnabled()) {
      {
        return;
      }
    }
    LOG.debug("a" + a);
  }

  void n9() {
    if (!LOG.isDebugEnabled()) {
      if (b) return;
      else return;
    }
    LOG.debug("a" + a);
  }

  void n10() {
    if (!LOG.isLoggable(Level.FINE)) {
      return;
    }
    LOG.fine("a" + a);
    LOG.log(Level.FINE, "a" + a);
  }

  void n11() {
    for (LOG.debug("a" + a); ; LOG.debug("a" + a)) LOG.debug("a" + a);
  }

  void n12() {
    x = LOG.debug("a" + a);
    r = () -> LOG.debug("a" + a);
    s =
        switch (b) {
          case 1 -> LOG.debug("a" + a);
          default -> 1;
        };
    switch (b) {
      case 1 -> LOG.debug("a" + a);
    }
    lab:
    LOG.debug("a" + a);
    if (LOG.isDebugEnabled())
      lab2:
      LOG.debug("a" + a);
  }
}
