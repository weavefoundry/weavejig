class ExhaustiveSwitches2 {
  enum E { A, B }
  final int f; int g;
  ExhaustiveSwitches2(E e) { switch (e) { case A: f = 1; break; case B: f = 2; break; default: throw new Error(); } }
  ExhaustiveSwitches2(E e, int i) { switch (e) { case A: g = 1; break; case B: g = 2; break; default: throw new Error(); } }
  void a(E e) { final int x; switch (e) { case A: x = 1; break; case B: x = 2; break; default: throw new Error(); } use(x); }
  void b(E e) { int x; switch (e) { case A: x = 1; break; case B: x = 2; break; default: throw new Error(); } use(x); }
  void c(E e) { int x = 0; switch (e) { case A: x = 1; break; case B: x = 2; break; default: throw new Error(); } use(x); }
  int d(E e) { switch (e) { case A: return 1; case B: return 2; default: throw new Error(); } }
  void e(E e) { int x; switch (e) { case A -> x = 1; case B -> x = 2; default -> throw new Error(); } use(x); }
  void f(E e) { final int x; switch (e) { case A -> x = 1; case B -> x = 2; default -> throw new Error(); } use(x); }
  void g(E e) { int x; switch (e) { case A -> { x = 1; } case B -> { x = 2; } default -> { x = 3; } } }
  void h(E e) { int x; switch (e) { case A: x = 1; break; case B: x = 2; break; default: x = 3; } }
  void i(E e) { int x; int y = switch (e) { case A: x = 1; yield 1; case B: x = 2; yield 2; default: throw new Error(); }; }
  void j(E e) { int x; switch (e) { case A: x = 1; break; case B: g = 2; break; default: throw new Error(); } }
  void k(E e) { switch (e) { case A: int x = 1; use(x); break; case B: x = 2; break; default: throw new Error(); } }
}
