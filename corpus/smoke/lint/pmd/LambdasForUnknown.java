import java.util.function.*;
import java.io.*;
class LambdasForUnknown { Unk g; Integer I; LambdasForUnknown o; String s; InputStream in;
  void run(Runnable r) { } void m1() { } String str(Object o) { return ""; }
  void a1() { g.x(() -> I.intValue()); }
  void a2() { g.x(() -> m1()); }
  void a3() { g.x(() -> o.m1()); }
  void a4() { g.x(t -> str(t)); }
  void a5() { g.x((String t) -> t.trim()); }
  void a6(InputStream p) { g.x(() -> p.close()); }
  void a7() { g.x(() -> LambdasForUnknown.st()); }
  void a8() { g.x(() -> toString()); }
  void a9() { g.x(() -> this.m1()); }
  void b1() { unk(() -> s.trim()); }
  void b2() { unk(() -> { o.m1(); }); }
  void b3() { unk(() -> { m1(); }); }
  void b4() { unk((String t) -> str(t)); }
  void b5() { unk(() -> { return I.intValue(); }); }
  void b6() { unk(() -> System.out.println()); }
  void b7(Unk u) { unk(() -> u.foo()); }
  void b8() { unk(t -> o.str(t)); }
  static void st() { }
  void c1() { run(() -> (m1())); Supplier<String> t = () -> (str(null)); }
  void c2() { Supplier<String> t = () -> (s.trim()); }
  void c3() { Supplier<String> t = () -> ((s.trim())); Supplier<String> u = () -> { return (s.trim()); }; }
  void c4() { Function<String, String> t = q -> (q.trim()); }
  void c5() { Function<String, String> t = q -> str((q)); }
  void c6() { Function<String, String> t = q -> (q).trim(); }
  void c7() { Function<String, String> t = q -> (o).str(q); }
}
class Lb2 { Lb2(Runnable r) { } void m() { } void n() { new Lb2(() -> m()); new Unk(() -> m()); new Lb2(1, () -> m()); Runnable r = x() ? () -> m() : null; Object o = (Unk) () -> m(); Unk u = () -> m(); }
 Unk w() { return () -> m(); } void h() { u = () -> m(); u.f = () -> m(); new Lb2((() -> m())); g((() -> m())); g(x ? () -> m() : null); Lb2.k(() -> m()); Lb2.k(() -> m(), 1); } static void k(Runnable r) { } Lb2 q() { return new Lb2(() -> m()) { void z() { } }; } Runnable[] rs = { () -> m() }; java.util.List<Unk> us = java.util.List.of(() -> m()); }
