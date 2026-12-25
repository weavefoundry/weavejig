import java.text.*;
import java.util.*;
class StaticFormatters {
  private static final SimpleDateFormat sdf = new SimpleDateFormat();
  static DateFormat df = DateFormat.getInstance();
  static Format fmt;
  static NumberFormat nf;
  static DecimalFormat dec;
  static MessageFormat mf;
  static ChoiceFormat cf;
  static java.text.SimpleDateFormat q;
  static Unknown u;
  SimpleDateFormat inst;
  void bar() {
    sdf.format(new Date());
    this.sdf.format(1);
    StaticFormatters.sdf.format(1);
    (sdf).format(1);
    df.parse("x");
    df.setLenient(true);
    fmt.format(1);
    nf.format(1);
    dec.format(1);
    mf.format(1);
    cf.format(1);
    q.format(1);
    inst.format(1);
    u.format(1);
    f(sdf);
    String s = sdf.toString() + sdf.format(1).trim();
    sdf.getCalendar().setTime(null);
    Object o = sdf;
    foo(sdf.format(1), df.format(2));
    synchronized (sdf) { sdf.format(1); df.format(1); }
    synchronized (this) { sdf.format(1); }
    synchronized (StaticFormatters.class) { if (true) { sdf.format(1); } }
    synchronized (df) { sdf.format(1); }
    Runnable r = () -> sdf.format(1);
    java.util.function.Function<Date, String> g = sdf::format;
    synchronized (sdf) { Runnable r2 = () -> sdf.format(1); }
    SimpleDateFormat sdf = null;
    sdf.format(1);
  }
  synchronized void baz() { sdf.format(1); }
  static synchronized void baz2() { sdf.format(1); }
  static final String X = sdf.format(1);
  static { sdf.format(1); }
  class Inner { void a() { sdf.format(1); } synchronized void b() { sdf.format(1); } }
  synchronized void c() { new Object() { void d() { sdf.format(1); } }; }
  void n(Object x, Condition c) throws Exception {
    notify();
    this.notify();
    x.notify();
    super.notify();
    x.notifyAll();
    x.notify(1);
    notify("a");
    foo().notify();
    Runnable r = this::notify;
    c.notify ();
    if (true) notify();
    StaticFormatters.this.notify();
    x
     .notify();
    StaticFormatters.notify();
  }
}
class Notifier { void notify(int a) {} void f() { notify(1); notify(); } }
class SubFmt extends SimpleDateFormat { }
class UseSub { static SubFmt s; static ThreadLocal<SimpleDateFormat> tl; static SimpleDateFormat[] arr; void f() { s.format(1); tl.get().format(1); arr[0].format(1); StaticFormatters.df.format(1); } }
