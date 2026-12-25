import java.util.*;
import java.util.function.*;
import java.util.stream.*;
class CollectionsOfUnknown { LinkedHashMap<String, Optional<String>> cs; Map<String, String> racks; List<Unk> members; List<String> names; Map<String, Integer> ints;
  void a() { cs = members.stream().map(c -> c.memberId).collect(Collectors.toMap(Function.identity(), c -> Optional.ofNullable(racks.get(c)), (a, b) -> a, LinkedHashMap::new)); }
  void b() { cs = names.stream().collect(Collectors.toMap(Function.identity(), c -> Optional.ofNullable(racks.get(c)), (a, b) -> a, LinkedHashMap::new)); }
  void c() { ints = names.stream().collect(Collectors.toMap(Function.identity(), c -> ints.get(c))); }
  void d() { cs = names.stream().collect(Collectors.toMap(c -> c, c -> Optional.ofNullable(racks.get(c)), (a, b) -> a, LinkedHashMap::new)); }
  void e() { cs = members.stream().map(c -> c.memberId).collect(Collectors.toMap(z -> "", c -> Optional.ofNullable(racks.get(c)), (a, b) -> a, LinkedHashMap::new)); }
  void f() { ints = members.stream().map(c -> c.memberId).collect(Collectors.toMap(z -> "", c -> ints.get(c))); }
  static <E, T extends E> void g(Set<E> s, T o, Set<T> t, E e) { s.contains(o); t.contains(e); }
  static <E, T> void h(Set<E> s, T o) { s.contains(o); }
}
