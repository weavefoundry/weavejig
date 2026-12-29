package com.example.smoke.lint.checkstyle;
public class Switches {
  int sw(Object o, int k, String s, boolean q) {
    switch (k) { case 1: while (q) { return 1; } case 2: foo(); }
    switch (k) { case 1: for (;;) { return 1; } case 2: foo(); }
    switch (k) { case 1: for (;;) { foo(); } case 2: foo(); }
    switch (k) { case 1: for (int i = 0; i < 2; i++) { return 1; } case 2: foo(); }
    switch (k) { case 1: for (int i : arr) { return 1; } case 2: foo(); }
    switch (k) { case 1: do { foo(); } while (q); case 2: foo(); }
    switch (k) { case 1: do { return 1; } while (q); case 2: foo(); }
    switch (k) { case 1: while (true) { break; } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } return 1; } case 2: foo(); }
    switch (k) { case 1: while (true) return 1; case 2: foo(); }
    switch (k) { case 1: while (1 == 1) foo(); case 2: foo(); }
    switch (k) { case 1: if (q) { return 1; } else if (o == null) { return 2; } else { break; } case 2: foo(); }
    switch (k) { case 1: if (q) { return 1; } else if (o == null) { return 2; } case 2: foo(); }
    switch (k) { case 1: try { foo(); } finally { return 1; } case 2: foo(); }
    switch (k) { case 1: try { return 1; } catch (Exception e) { return 2; } case 2: foo(); }
    switch (k) { case 1: try { return 1; } catch (Exception e) { return 2; } finally { foo(); } case 2: foo(); }
    switch (k) { case 1: try { foo(); } catch (Exception e) { return 2; } case 2: foo(); }
    switch (k) { case 1: try (var a = b()) { return 1; } case 2: foo(); }
    switch (k) { case 1: synchronized (this) { foo(); } case 2: foo(); }
    switch (k) { case 1: a: { return 1; } case 2: foo(); }
    switch (k) { case 1: a: { break a; } case 2: foo(); }
    switch (k) { case 1: a: while (true) { foo(); } case 2: foo(); }
    switch (k) { case 1: { { break; } } case 2: foo(); }
    switch (k) { case 1: throw new X(); case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: return 1; case 2: foo(); break; default: return 2; } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: case 3: return 1; case 2: default: return 2; } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1 -> { return 1; } default -> { return 2; } } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: return 1; case 2: return 2; } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: return 1; case 2: throw new X(); } break; case 2: foo(); }
    switch (k) { case 1: case 2: case 3: }
    switch (k) { case 1: case 2: case 3: foo(); }
    switch (k) { case 1: case 2: foo(); case 3: }
    switch (k) { case 1, 2: foo(); }
    switch (k) { case 1: break; foo(); case 3: }
    switch (k) { case 1: return 1; ; case 3: }
    switch (k) { case 1: { return 1; } ; case 3: }
    switch (k) { case 1: class L { } case 3: }
    switch (k) { case 1: int z = 1; case 3: }
    switch (k) { case 1: System.exit(1); case 3: }
    switch (k) { default: foo(); break; case 3: foo(); break; }
    switch (k) { case 1: do { break; } while (true); case 3: }
    switch (k) { case 1: do { foo(); } while (true); case 3: }
    switch (k) { case 1: do { continue; } while (true); case 3: }
    switch (k) { case 1: while (true) { continue; } case 3: }
    switch (k) { case 1: while (true) { while (true) { break; } } case 3: }
    x: for (;;) { switch (k) { case 1: while (true) { break x; } case 3: } }
    switch (k) { case 1: while (true) { switch (k) { case 1: break; } } case 3: }
    switch (k) { case 1: yield1(); break; }
    switch (k) { case 1: foo(); }
    switch (k) { case 1: if (true) { return 1; } case 2: }
    switch (k) { case 1: if (q) { break; } else { } case 2: }
    switch (k) { case 1: assert false; case 2: }
    switch (k) { case 1: while (!false) { foo(); } case 2: }
    switch (k) { case 1: while ((true)) { foo(); } case 2: }
    switch (k) { case 1: for (;true;) { foo(); } case 2: }
    int y = switch (k) { case 1: yield 1; default: throw new X(); };
    int y3 = switch (k) { case 1: { yield 1; } default: { yield 2; } };
    switch (k) { case 1 -> foo(); default -> foo(); }
    foo(switch (k) { case 1: yield 1; default: yield 2; });
    return 0;
  }
  void when(Object o, boolean q, String s, int k) {
    switch (o) {
      case S2(String b, Object z) -> { if (q) foo(); }
      case S1 s1 -> { /* c */ if (q) foo(); }
      case S1 s1 -> { if (q) { foo(); } ; }
      case S1 s1 -> { if (q) { foo(); } int a; }
      case S1 s1 -> { { if (q) { foo(); } } }
      case S1 s1 -> { if (q) { foo(); } else if (k == 1) { foo(); } }
      case final S1 s1 -> { if (q) { foo(); } }
      case null -> { if (q) { foo(); } }
      case null, default -> { if (q) { foo(); } }
    }
    switch (k) { case 1 -> { if (q) { foo(); } } default -> {} }
    int w = switch (o) { case S1 z -> { if (q) { yield 1; } } default -> 1; };
    switch (s) { case "a" -> { if (q) { foo(); } } default -> {} }
    switch (s) { case "a": default: }
    switch (s) { case ("a"): default: }
    switch (s) { case "a" + "b": default: }
    switch (s) { case "a" + C: default: }
    switch (s) { case B.C: default: }
    switch (s) { case C: break; case "x": break; }
    switch (s) { case C, "x": break; }
    switch (s) { case C, "x": break; case null: }
    int v = switch (s) { case "x" -> 1; default -> 2; };
    int v1 = switch (s) { case "x" -> 1; case null, default -> 2; };
    int v2 = switch (s) { case Switches.C -> 1; default -> switch (s) { case "u" -> 1; default -> 1; }; };
    switch (s) { case Switches.C -> foo(); case C -> { switch (s) { case null -> foo(); default -> foo(); } } case "y" -> foo(); default -> foo(); }
    switch (s) { case "y" -> { switch (s) { case null -> foo(); default -> foo(); } } default -> foo(); }
    switch (s) { case A -> { switch (s) { case "A" -> foo(); default -> foo(); } } default -> foo(); }
    switch (s) { case A -> foo("x"); default -> foo(); }
    switch (o) { case S1(var x) -> foo("x"); default -> foo(); }
    switch (o) { case S1 x when x.y == null -> foo("x"); default -> foo(); }
    switch (k) { case (int) 'a' -> foo("x"); default -> foo(); }
  }
}
