package pmd;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.slf4j.Marker;
import org.slf4j.MarkerFactory;

/** Probes for the rule InvalidLogMessageFormat. */
class InvalidLogMessageFormat {
  private static final Logger LOG = LoggerFactory.getLogger(InvalidLogMessageFormat.class);
  private static final String ONE = "one {}";
  private static final String TWO = "two" + " {} {}";
  private final String fin = "fin {}";
  private String nonfin = "nonfin {}";
  private static String nonfin2 = "nonfin {}";
  Logger inst;

  void m(String a, int b, Exception e, Object[] arr, Marker mk, Throwable t, Foo foo, Object o) {
    LOG.error("a {}");
    LOG.error("a %s");
    LOG.error("a {}", a);
    LOG.error("a {} {}", a);
    LOG.error("a {}", a, b);
    LOG.error("a {}", a, e);
    LOG.error("a {} {}", a, e);
    LOG.error("a", e);
    LOG.error("a {}", e);
    LOG.error("a", a);
    LOG.error("a", a, e);
    LOG.error("a {}", a, b, e);
    LOG.error("a %s", a);
    LOG.error("a %s %s", a);
    LOG.error("a %s", a, b);
    LOG.error("a %s {}", a);
    LOG.error("a %s {}", a, b);
    LOG.error("a %d", a);
    LOG.error("a %5d %-3s", a);
    LOG.error("a 100% sure", a);
    LOG.error("a 100%");
    LOG.error("a %%");
    LOG.error("a %n");
    LOG.error("a \\{}", a);
    LOG.error("a \\{}");
    LOG.error("a \\\\{}", a);
    LOG.error("a { }", a);
    LOG.error("a {0}", a);
    LOG.error("a {}", arr);
    LOG.error("a {} {}", new Object[] {a, b});
    LOG.error("a {} {}", new Object[] {a});
    LOG.error("a {} {}", new Object[] {a, b, e});
    LOG.error("a {}", new Object[] {a, b});
    LOG.error("a {} {}", new String[] {a});
    LOG.error("a" + " {}");
    LOG.error("a" + a + " {}");
    LOG.error("a" + a + " {}", b);
    LOG.error(a + " {} {}", b);
    LOG.error(ONE);
    LOG.error(ONE, a);
    LOG.error(ONE, a, b);
    LOG.error(TWO, a);
    LOG.error(InvalidLogMessageFormat.TWO, a);
    LOG.error(fin);
    LOG.error(nonfin);
    LOG.error(nonfin2);
    String loc = "loc {}";
    LOG.error(loc);
    final String loc2 = "loc {}";
    LOG.error(loc2);
    LOG.error(a);
    LOG.error(a, b);
    LOG.error(mk, "a {}");
    LOG.error(mk, "a {}", a);
    LOG.error(mk, "a {}", a, b);
    LOG.error(MarkerFactory.getMarker("x"), "a {}", a, b);
    LOG.error(foo, "a {}", a, b);
    LOG.warn("a {}");
    LOG.info("a {}");
    LOG.debug("a {}");
    LOG.trace("a {}");
    LOG.fatal("a {}");
    LOG.log("a {}");
    inst.error("a {}");
    this.inst.error("a {}");
    foo.error("a {}");
    foo.log.error("a {}");
    LoggerFactory.getLogger("x").error("a {}");
    LOG.atError().log("a {}");
    LOG.error("a {}", new RuntimeException());
    LOG.error("a", new RuntimeException());
    LOG.error("a {}", a, new RuntimeException());
    LOG.error("a {}", a, new Foo());
    LOG.error("a", new Foo());
    LOG.error("a", foo);
    LOG.error("a", t);
    LOG.error("a", o);
    LOG.error("a", (Throwable) o);
    LOG.error("a", e.getCause());
    LOG.error("a", () -> a);
    LOG.error("a {}", () -> a);
    LOG.error("a {}", a, () -> a);
    LOG.error(
        """
        a {}
        """);
    LOG.error(String.format("a %s", a));
    LOG.error(String.format("a {}", a));
    LOG.error(String.format("a {}"), a);
    LOG.error(b ? "a {}" : "b {}");
    LOG.error(("a {}"));
    LOG.error("a {}{}", a);
    LOG.error("a {}".trim());
    LOG.error('c' + "{}");
    LOG.error(null);
    LOG.error();
    try {
      f();
    } catch (Exception | Error x) {
      LOG.error("a {}", x);
      LOG.error("a", x);
      LOG.error("a {}", a, x);
      LOG.error("a", a, x);
    }
    try {
      f();
    } catch (Unknown x) {
      LOG.error("a {}", x);
      LOG.error("a", x);
      LOG.error("a {}", a, x);
      LOG.error("a", a, x);
    }
  }
}
