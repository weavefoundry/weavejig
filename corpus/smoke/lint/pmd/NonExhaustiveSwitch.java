import java.util.concurrent.TimeUnit;
class NonExhaustiveSwitch {
  enum E { A, B }
  enum One { X }
  sealed interface S permits S1, S2 {}
  record S1() implements S {}
  record S2() implements S {}
  void m(int i, String s, E e, Unknown u, TimeUnit t, Object o, Integer boxed, char c, S sealed, One one) {
    switch (i) { case 1: break; }
    switch (i) { case 1: break; default: break; }
    switch (s) { case "a": break; }
    switch (e) { case A: break; }
    switch (e) { case A: break; case B: break; }
    switch (u) { case A: break; }
    switch (u.foo()) { case 1: break; }
    switch (t) { case SECONDS: break; }
    switch (boxed) { case 1: break; }
    switch (c) { case 'a': break; }
    switch (i) { case 1 -> {} }
    switch (e) { case A -> {} }
    switch (e) { case A -> {} case B -> {} }
    switch (i) { }
    switch (o) { case String str -> {} default -> {} }
    switch (sealed) { case S1 s1 -> {} case S2 s2 -> {} }
    switch (one) { case X: break; }
    switch (e) { case A, B: break; }
    switch (unknown()) { case 1: break; }
    switch (E.valueOf(s)) { case A: break; }
    int r = switch (i) { case 1 -> 2; default -> 3; };
  }
  ;
  void n() {
    ;
    int x = 1;;
    for (;;) ;
  }
  enum Q { A; ; }
  enum Q2 { A, ; int f; }
  interface I { ; }
};
