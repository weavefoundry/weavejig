import java.util.*;
class VarargsOfGenerics<T> { VarargsOfGenerics(Class<? super T> c, T... t) { } void ob(Object... o) { } static <E> void e(E... e) { } <N extends Number> void nu(Number... n) { } T[] tf;
  static <E> VarargsOfGenerics<E> of(E... c) { return new VarargsOfGenerics<>(Object.class, c); }
  <E> void a(E... c) { ob(c); ob(tf); e(c); e(tf); }
  <E extends Number> void b(E... c) { ob(c); nu(c); e(c); }
  <E extends Comparable<E>> void c(E... c) { ob(c); e(c); }
  void d(String[] s) { Set.<String[]>of(s); Set.of(s); List.<String>of(s); Arrays.<String[]>asList(s); Arrays.asList(s); Arrays.<Object>asList(s); VarargsOfGenerics.<Object>e(s); VarargsOfGenerics.<String[]>e(s); VarargsOfGenerics.<Object>e((Object[]) s); }
  void g(String[] s) { new VarargsOfGenerics<>(null, s); new VarargsOfGenerics<Object>(null, s); new VarargsOfGenerics2<>(s); new VarargsOfGenerics2<Object>(s); }
  void f(Object[][] s) { ob(s); e(s); }
}
class VarargsOfGenerics2<T> { VarargsOfGenerics2(Object... s) { } }
