package a;
import java.util.*;
import java.util.stream.*;
import java.util.function.*;
import org.x.Foreign;
class SizeComparisons<T extends Collection<String>> extends ArrayList<String> {
  List<String> l; Map<String, List<String>> m; T t; Foreign f; String s; Properties p; BitSet bs; Mine mine; Mine2 mine2;
  interface Mine { int size(); boolean isEmpty(); }
  interface Mine2 extends List<String> { }
  void a() {
    boolean b;
    b = l.size() == 0;
    b = l.size() != 0;
    b = l.size() > 0;
    b = l.size() < 1;
    b = l.size() >= 1;
    b = l.size() <= 0;
    b = l.size() >= 0;
    b = l.size() < 0;
    b = l.size() == 1;
    b = l.size() != 1;
    b = l.size() > 1;
    b = l.size() <= 1;
    b = 0 == l.size();
    b = 0 != l.size();
    b = 0 < l.size();
    b = 0 > l.size();
    b = 1 > l.size();
    b = 1 <= l.size();
    b = 0 >= l.size();
    b = 0 <= l.size();
    b = 1 == l.size();
    b = (l.size()) == 0;
    b = l.size() == (0);
    b = l.size() == 0L;
    b = l.size() == 0x0;
    b = m.size() == 0;
    b = t.size() == 0;
    b = f.size() == 0;
    b = s.length() == 0;
    b = p.size() == 0;
    b = bs.size() == 0;
    b = mine.size() == 0;
    b = mine2.size() == 0;
    b = size() == 0;
    b = this.size() == 0;
    b = super.size() == 0;
    b = SizeComparisons.this.size() == 0;
    b = m.get("").size() == 0;
    b = new ArrayList<>().size() == 0;
    b = l.stream().collect(Collectors.toList()).size() > 0;
    b = Arrays.asList(1).size() == 0;
    var v = new ArrayList<>(l);
    b = v.size() == 0;
    Predicate<List<String>> pr = x -> x.size() == 0;
    m.forEach((k, x) -> { if (x.size() == 0) { } });
    for (var e : m.entrySet()) { b = e.getValue().size() > 0; }
    b = l
       .size() == 0;
    b = (l).size() == 0;
    b = l.size() == 0 && l.size() == 0;
    b = l.size() + 1 == 0;
    b = l.size() == '\0';
    b = l.size() == 0.0;
    int n = l.size();
    b = n == 0;
    b = m.values().stream().filter(q -> q.size() > 0).count() == 0;
    b = Stream.of(l).anyMatch(z -> z.size() == 0);
    b = ((List<?>) (Object) l).size() == 0;
    switch (l.size()) { case 0: }
    b = l.size() == 00;
    b = l.size() == -0;
    b = l.size() == 1L;
  }
}
class Other { int size() { return 1; } boolean isEmpty() { return size() == 0; } boolean q() { return this.size() == 0; } }
class Lst extends AbstractList<String> { public int size() { return 1; } public boolean isEmpty() { return size() == 0; } public boolean isEmpty2() { return size() == 0 || this.size() > 0; } public String get(int i) { return null; } 
  class In { boolean z() { return size() == 0 || Lst.this.size() == 0; } }
  boolean isEmpty(int x) { return size() == 0; } }
