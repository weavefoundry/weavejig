package a;
import java.util.*;
class CalendarsChanged {
  Object m0() { GregorianCalendar c = new GregorianCalendar(); c.setTimeInMillis(1); return c.getTime(); }
  Object m1() { GregorianCalendar c = new GregorianCalendar(); c.set(1, 1); return c.getTime(); }
  Object m2() { GregorianCalendar c = new GregorianCalendar(); c.set(1, 1, 1); return c.getTime(); }
  Object m3() { GregorianCalendar c = new GregorianCalendar(); c.roll(1, 1); return c.getTime(); }
  Object m4() { GregorianCalendar c = new GregorianCalendar(); c.roll(1, true); return c.getTime(); }
  Object m5() { GregorianCalendar c = new GregorianCalendar(); c.clear(); return c.getTime(); }
  Object m6() { GregorianCalendar c = new GregorianCalendar(); c.clear(1); return c.getTime(); }
  Object m7() { GregorianCalendar c = new GregorianCalendar(); c.add(1, 1); return c.getTime(); }
  Object m8() { GregorianCalendar c = new GregorianCalendar(); c.setTimeZone(null); return c.getTime(); }
  Object m9() { GregorianCalendar c = new GregorianCalendar(); c.setLenient(true); return c.getTime(); }
  Object m10() { GregorianCalendar c = new GregorianCalendar(); c.setFirstDayOfWeek(1); return c.getTime(); }
  Object m11() { GregorianCalendar c = new GregorianCalendar(); c.setMinimalDaysInFirstWeek(1); return c.getTime(); }
  Object m12() { GregorianCalendar c = new GregorianCalendar(); c.setWeekDate(1, 1, 1); return c.getTime(); }
  Object m13() { GregorianCalendar c = new GregorianCalendar(); c.get(1); return c.getTime(); }
  Object m14() { GregorianCalendar c = new GregorianCalendar(); c.before(null); return c.getTime(); }
  Object m15() { GregorianCalendar c = new GregorianCalendar(); c.compareTo(null); return c.getTime(); }
  Object m16() { GregorianCalendar c = new GregorianCalendar(); c.clone(); return c.getTime(); }
  Object m17() { GregorianCalendar c = new GregorianCalendar(); c.getActualMaximum(1); return c.getTime(); }
  Object m18() { GregorianCalendar c = new GregorianCalendar(); c.toInstant(); return c.getTime(); }
  Object m19() { GregorianCalendar c = new GregorianCalendar(); c.equals(null); return c.getTime(); }
  Object m20() { GregorianCalendar c = new GregorianCalendar(); c.addX(1); return c.getTime(); }
  Object m21() { GregorianCalendar c = new GregorianCalendar(); c.setup(); return c.getTime(); }
  Object m22() { GregorianCalendar c = new GregorianCalendar(); c.setGregorianChange(null); return c.getTime(); }
  Object m23() { GregorianCalendar c = new GregorianCalendar(); c.hashCode(); return c.getTime(); }
  Object m24() { GregorianCalendar c = new GregorianCalendar(); c.toString(); return c.getTime(); }
  Object n1() { Calendar c = Calendar.getInstance(); Runnable r = () -> c.add(1, 1); return c.getTime(); }
  Object n2() { Calendar c = Calendar.getInstance(); c.getTime().setTime(1); return c.getTime(); }
  Object n3() { Calendar c = Calendar.getInstance(); Calendar d = c; d.add(1, 1); return c.getTime(); }
  Object n4() { Calendar c = Calendar.getInstance(); (c).add(1, 1); return c.getTime(); }
  Object n5() { Calendar c = Calendar.getInstance(); c.add(1, 1); return Calendar.getInstance().getTime(); }
  Object n6() { try (var x = foo()) { Calendar c = Calendar.getInstance(); return c.getTime(); } }
  Object n7() { Calendar c = java.util.Calendar.getInstance(), d = null; return c.getTime(); }
  Object n8() { Calendar c = (Calendar.getInstance()); return c.getTime(); }
  Object n9() { return c9.getTime(); } static final Calendar c9 = Calendar.getInstance();
  Object n10() { Calendar c = Calendar.getInstance(); Object o = c::getTime; return (c).getTime(); }
  Object n11() { Calendar c = Calendar.getInstance(Locale.US); return c.getTime(); }
  Object n12() { return Calendar.getInstance(Locale.US).getTime(); }
}
