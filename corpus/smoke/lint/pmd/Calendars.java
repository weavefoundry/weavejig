package a;
import java.util.*;
class Calendars {
  Calendar field = Calendar.getInstance();
  Object a(TimeZone tz, boolean b) {
    Object x = field.getTime();
    Calendar c = Calendar.getInstance();
    x = c.getTime();
    x = c.getTime();
    Calendar d = Calendar.getInstance();
    d.add(Calendar.DATE, 1);
    x = d.getTime();
    Calendar e = Calendar.getInstance();
    x = e.getTime();
    e.add(Calendar.DATE, 1);
    Calendar f = Calendar.getInstance();
    f = null;
    x = f.getTime();
    Calendar g;
    g = Calendar.getInstance();
    x = g.getTime();
    Calendar h = new GregorianCalendar();
    x = h.getTimeInMillis();
    GregorianCalendar i = new GregorianCalendar();
    x = i.getTimeInMillis();
    Calendar j = Calendar.getInstance(tz);
    x = j.getTimeInMillis();
    Calendar k = Calendar.getInstance();
    a(k); x = k.getTime();
    Calendar l = Calendar.getInstance();
    if (b) { x = l.getTime(); }
    Calendar m = Calendar.getInstance();
    x = m.getTime(); x = m.get(Calendar.YEAR);
    var n = Calendar.getInstance();
    x = n.getTime();
    final Calendar o = Calendar.getInstance();
    Runnable r = () -> o.getTime();
    Calendar p = Calendar.getInstance();
    x = p.getTimeZone(); x = p.getTime();
    Calendar q = Calendar.getInstance(), s = Calendar.getInstance();
    x = q.getTime(); x = s.getTime();
    Calendar t = Calendar.getInstance();
    t.setTime(null); x = t.getTime();
    Calendar u = Calendar.getInstance();
    x = "" + u.getTime().getTime();
    Calendar v = b ? Calendar.getInstance() : null;
    x = v.getTime();
    Calendar w = (Calendar) Calendar.getInstance();
    x = w.getTime();
    Object y = Calendar.getInstance();
    x = ((Calendar) y).getTime();
    { x = c.getTime(); }
    Calendar z = Calendar.getInstance(); f = z; x = z.getTime();
    return x;
  }
  void a(Calendar c) { }
  long aa() { Calendar c = Calendar.getInstance(); for (;;) { c.add(1, 1); c.getTimeInMillis(); } }
  long bb() { final long now = Calendar.getInstance().getTimeInMillis(); return now; }
  class My extends GregorianCalendar { long q() { return getTimeInMillis() + this.getTimeInMillis() + new My().getTimeInMillis(); } }
}
