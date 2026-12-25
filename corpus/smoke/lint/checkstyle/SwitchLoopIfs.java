package com.example.smoke.lint.checkstyle;
public class SwitchLoopIfs {
  int sw(Object o, int k, boolean q) {
    switch (k) { case 1: while (true) { if (q) { return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { throw new X(); } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { continue; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { if (p) break; else break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { { if (q) break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { a: if (q) break; } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) foo(); else if (p) break; } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) foo(); else if (p) foo(); else break; } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { { break; } } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { try { break; } finally { } } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); break; } catch (X e) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); break; } catch (X e) { return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); break; } catch (X e) { continue; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else { return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else { continue; } } case 2: foo(); }
    switch (k) { case 1: { foo(); while (true) { foo(); } } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); return 1; } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); if (q) { return 1; } else { return 2; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); return; } catch (X e) { } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); break; } catch (X e) { } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); break; } catch (X e) { foo(); } finally { foo(); } } case 2: foo(); }
    switch (k) { case 1: for (;;) { switch (k) { case 1: return 1; case 2: break; } } case 2: foo(); }
  }
  void o1(Object o) { if (o instanceof String s) { } throw s = ""; }
  void o5(Object o) { if (o instanceof String s) { } break; }
  void o6(Object o) { if (o instanceof String s) { } assert (s = "") == null; }
  void o7(Object o) { if (o instanceof String s) { } if (p) { } else if (q) { s = ""; } }
  void o8(Object o) { if (o instanceof String s) { } ; s = ""; }
  void p1(Object o) { if (!(o instanceof String s)) return; s = ""; }
  void p2(Object o) { if (q) { foo(); } else if (!(o instanceof String s)) { return; } else if (p) { s = ""; } }
  void p3(Object o) { if (o instanceof String s) foo(); if (p) foo(); s = ""; }
  void p4(Object o) { if (o instanceof String s) { y = x -> { s = ""; }; } }
  void p5(Object o) { x(() -> o instanceof String s ? (s = "") : 1); }
  void p7(Object o) { if (o instanceof String s) { } switch (s = "") { } }
}
