import java.util.*;
import java.util.function.*;
import java.util.stream.*;
class WildcardCasts<T> {
  static class Ad<A> { } static class Rec<A> extends Ad<A> { Rec(Class<A> c) { } }
  Class<? extends T> a(T value) { return (Class<? extends T>) (value == null ? Object.class : value.getClass()); }
  T[] b(T[] source, Class<? extends Object[]> t) { return (T[]) Arrays.copyOf(source, 1, (Class<? extends T[]>) source.getClass()); }
  Ad<T> c(Class<? super T> raw) { Ad<T> x = (Ad<T>) new Rec<>(raw); return x; }
  void d(List<? extends Number> l, List<? super Integer> s, List<?> w) {
    Number n = (Number) l.get(0);
    Object o = (Object) s.get(0);
    Number m = (Number) l.stream().map(x -> x).findFirst().get();
    Number p = (Number) l.stream().filter(x -> x.intValue() > 0).findFirst().get();
    List<Number> q = (List<Number>) l.stream().collect(Collectors.toList());
    int i = (int) l.stream().mapToInt(x -> x.intValue()).sum();
    Object r = (Object) Collections.max((List) l);
    List<Number> t = (List<Number>) (i > 0 ? new ArrayList<Number>() : l);
    List<Number> u = (List<Number>) (i > 0 ? new ArrayList<Number>() : new LinkedList<Number>());
    List<? extends Number> v = (List<? extends Number>) (i > 0 ? new ArrayList<Number>() : l);
    Object z = (Object) Collections.unmodifiableList(l).get(0);
    Number z2 = (Number) Collections.unmodifiableList(l).get(0);
    List<? extends Number> z3 = (List<? extends Number>) Collections.unmodifiableList(l);
    List<Number> z4 = (List<Number>) Collections.unmodifiableList(l);
    Number z5 = (Number) new ArrayList<>(l).get(0);
  }
}
