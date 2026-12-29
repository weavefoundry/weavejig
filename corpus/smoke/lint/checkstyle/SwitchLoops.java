package com.example.smoke.lint.checkstyle;
public class SwitchLoops {
  int sw(Object o, int k, boolean q) {
    switch (k) { case 1: while (true) { if (q) { break; } foo(); } case 2: foo(); }
    switch (k) { case 1: y: while (true) { while (q) { break y; } } case 2: foo(); }
    switch (k) { case 1: y: while (true) { break y; } case 2: foo(); }
    switch (k) { case 1: { while (true) { foo(); } } case 2: foo(); }
    switch (k) { case 1: if (q) { while (true) { foo(); } } else { return 1; } case 2: foo(); }
    switch (k) { case 1: for (;;) { if (q) break; foo(); } case 2: foo(); }
    switch (k) { case 1: for (;;) { if (q) return 1; foo(); } case 2: foo(); }
    switch (k) { case 1: for (;;) { switch (k) { case 1: break; } foo(); } case 2: foo(); }
    switch (k) { case 1: for (;;) { foo(() -> { for (;;) { break; } }); } case 2: foo(); }
    switch (k) { case 1: for (;;) { try { break; } finally { } } case 2: foo(); }
    switch (k) { case 1: do { if (q) { break; } } while (true); case 2: foo(); }
    switch (k) { case 1: for (;q;) { foo(); } case 2: foo(); }
    switch (k) { case 1: for (;;); case 2: foo(); }
    switch (k) { case 1: while (true); case 2: foo(); }
    switch (k) { case 1: while (true) {} case 2: foo(); }
    switch (k) { case 1: while (false) { return 1; } case 2: foo(); }
    switch (k) { case 1: while (q) { if (q) { break; } else { return 1; } } case 2: foo(); }
    switch (k) { case 1: while (q) { break; } case 2: foo(); }
    switch (k) { case 1: while (q) { continue; } case 2: foo(); }
    switch (k) { case 1: while (q) { throw new X(); } case 2: foo(); }
    switch (k) { case 1: try { while (true) {} } catch (X e) { return 2; } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: while (true) {} } case 2: foo(); }
    switch (k) { case 1: switch (k) { } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 2: return 1; case 1: } case 2: foo(); }
    switch (k) { case 1: a: { foo(); } case 2: foo(); }
    switch (k) { case 1: a: for (int x : y) { continue a; } case 2: foo(); }
    switch (k) { case 1: a: { if (q) { break a; } return 1; } case 2: foo(); }
    switch (k) { case 1: {} case 2: foo(); }
    switch (k) { case 1: { } }
    switch (k) { case 1: foo(); break; case 2: { } default: }
    switch (k) { case 1: {} break; case 2: foo(); }
    switch (k) { case 1: foo(); return; // c
      case 2: foo(); }
    switch (k) { case 1: foo(); // fall through
      case 2: foo(); }
    switch (k) { case 1: while (true) foo(); case 2: foo(); }
    switch (k) { case 1: while (true) if (q) break; case 2: foo(); }
    switch (k) { case 1: try { return 1; } finally { return 2; } case 2: }
    switch (k) { case 1: try { foo(); } finally { while (true) {} } case 2: }
  }
  void gen(Object o) {
    if (o instanceof G<String, ?>(var t)) {}
    if (o instanceof G<? extends A, ? super B>(var t)) {}
    if (o instanceof G<?, ?>(var t)) {}
    if (o
        != null && o instanceof String) {}
    if (o !=
        null && o instanceof String) {}
    if (o != null && (o
          instanceof String)) {}
  }
}
