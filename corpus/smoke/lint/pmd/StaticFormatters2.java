import java.text.*;
import java.util.*;
class StaticFormatters2 {
  static final SimpleDateFormat sdf = new SimpleDateFormat();
  static final Object LOCK = new Object();
  static final ThreadLocal<DateFormat> TL = null;
  static final Map<String, DateFormat> MAP = null;
  static final java.time.format.DateTimeFormatter DTF = null;
  static final ListFormat LF = null;
  static final CompactNumberFormat CNF = null;
  void a() {
    synchronized (sdf) { synchronized (this) { sdf.format(1); } }
    synchronized (StaticFormatters2.sdf) { sdf.format(1); }
    synchronized (sdf) { StaticFormatters2.sdf.format(1); }
    synchronized ((sdf)) { sdf.format(1); }
    synchronized (sdf) { new Object() { void f() { sdf.format(1); } }; }
    TL.get().format(1);
    MAP.get("").format(1);
    DTF.format(null);
    LF.format((Object) null);
    CNF.format(1);
    synchronized (LOCK) { sdf.format(1); }
    sdf.hashCode(); sdf.equals(null); sdf.notify(); sdf.getClass(); sdf.clone(); 
    ((SimpleDateFormat) sdf.clone()).format(1);
    DateFormat.getDateInstance().format(1);
    SimpleDateFormat local = sdf;
    local.format(1);
  }
  static synchronized void s1() { sdf.format(1); }
  synchronized void s2() { sdf.format(1); }
  synchronized void s3() { Runnable r = () -> sdf.format(1); new Object() { void f() { sdf.format(1); } }; }
  static { Runnable r = () -> sdf.format(1); new Object() { void f() { sdf.format(1); } }; }
  { sdf.setLenient(true); }
  StaticFormatters2() { sdf.setLenient(true); }
  static class N extends StaticFormatters2 { void f() { sdf.format(1); } }
  static Object o = new Object() { void f() { sdf.format(1); } };
}
class Other extends StaticFormatters2 { void f() { sdf.format(1); } synchronized static void g() { sdf.format(1); } }
interface IF { DateFormat C = null; default void f() { C.format(null); } }
