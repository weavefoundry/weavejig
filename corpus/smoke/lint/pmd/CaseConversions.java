package a;
import java.util.*;
import java.util.stream.*;
import java.util.function.*;
import java.text.*;
import org.x.Foreign;
class CaseConversions {
  String s; Foreign f; char c; List<String> l; Object o; Mine mine; StringBuilder sb; CharSequence cs;
  static class Mine { String toLowerCase() { return ""; } boolean equalsIgnoreCase(String s) { return true; } }
  void a(String other) {
    String x; boolean b;
    x = s.toLowerCase();
    x = s.toUpperCase();
    x = s.toLowerCase(Locale.ROOT);
    x = (s).toUpperCase();
    x = "a".toLowerCase();
    x = (s + "a").toLowerCase();
    x = f.toLowerCase();
    x = f.getName().toLowerCase();
    x = mine.toLowerCase();
    x = Character.toLowerCase(c) + "";
    x = o.toString().toLowerCase();
    x = f.toString().toLowerCase();
    x = l.get(0).toLowerCase();
    l.stream().map(q -> q.toLowerCase());
    l.stream().map(String::toLowerCase);
    x = s.trim().toLowerCase().trim();
    x = s
       .toLowerCase();
    b = s.toLowerCase().equals("a");
    b = "a".equals(s.toLowerCase());
    b = s.toLowerCase().equals(other.toLowerCase());
    b = s.toLowerCase().equalsIgnoreCase("a");
    b = "a".equalsIgnoreCase(s.toUpperCase());
    b = s.toLowerCase(Locale.ROOT).equals("a");
    b = s.toLowerCase(Locale.ROOT).equalsIgnoreCase("a");
    b = "a".equalsIgnoreCase(s.toUpperCase(Locale.ROOT));
    b = "a".equals(s.toUpperCase(Locale.ROOT));
    b = f.toLowerCase().equals("a");
    b = f.toLowerCase().equalsIgnoreCase("a");
    b = "a".equalsIgnoreCase(f.toLowerCase());
    b = "a".equals(f.toLowerCase());
    b = mine.toLowerCase().equals("a");
    b = "a".equalsIgnoreCase(mine.toLowerCase());
    b = mine.equalsIgnoreCase(s.toLowerCase());
    b = o.equals(s.toLowerCase());
    b = f.equals(s.toLowerCase());
    b = Objects.equals(s.toLowerCase(), "a");
    b = s.toLowerCase().contentEquals("a");
    b = s.toLowerCase().trim().equals("a");
    b = (s.toLowerCase()).equals("a");
    b = "a".equals((s.toLowerCase()));
    b = s.toLowerCase().compareTo("a") == 0;
    b = s.toLowerCase().compareToIgnoreCase("a") == 0;
    b = s.toLowerCase() == "a";
    b = other.trim().toUpperCase().equals(s);
    b = l.stream().anyMatch(q -> q.toLowerCase().equals(other));
    b = s.toLowerCase().startsWith("a");
    b = s.toLowerCase().equals(null);
    b = s.toLowerCase().equals(o);
    b = s.toLowerCase().equals(f.getName());
    switch (s.toLowerCase()) { default: }
    b = s.toLowerCase().equals("a") || s.toUpperCase().equals("B");
    b = CaseConversions.super.toString().toLowerCase().isEmpty();
  }
  void b(char ch, StringBuffer q, int i, Character bx) {
    Object x;
    x = new StringBuffer('a');
    x = new StringBuilder('a');
    x = new StringBuilder("a");
    x = new StringBuilder(('a'));
    x = new StringBuilder(ch);
    x = new StringBuilder((char) 1);
    x = new StringBuilder(bx);
    x = new StringBuilder('a' + 1);
    x = new java.lang.StringBuilder('a');
    x = new StringBuilder('a') { };
    x = new StringBuilder(i > 1 ? 'a' : 'b');
    x = new StringBuilder('a').append("");
    x = new String('a');
  }
  Object cal(Calendar p, TimeZone tz) {
    Object x = Calendar.getInstance().getTime();
    x = Calendar.getInstance().getTimeInMillis();
    x = Calendar.getInstance(tz).getTime();
    x = Calendar.getInstance(tz, Locale.US).getTimeInMillis();
    x = new GregorianCalendar().getTime();
    x = new GregorianCalendar(1, 2, 3).getTime();
    x = GregorianCalendar.getInstance().getTime();
    x = java.util.Calendar.getInstance().getTime();
    x = p.getTime();
    Calendar c = Calendar.getInstance();
    x = c.getTime();
    x = Calendar.getInstance();
    x = Calendar.getInstance().get(Calendar.YEAR);
    x = new Date(Calendar.getInstance().getTimeInMillis());
    x = (Calendar.getInstance()).getTime();
    x = Calendar.getInstance().getTime().getTime();
    x = Calendar.getInstance()
       .getTime();
    Calendar d = Calendar.getInstance();
    long l = d.getTimeInMillis();
    x = Calendar.getInstance().toInstant();
    x = new Calendar.Builder().build().getTime();
    x = new GregorianCalendar(tz).getTimeInMillis();
    return x;
  }
}
