class SwitchLabels {
  int k;
  void f() {
    x: for (;;) { switch (k) { case 1: while (true) { break x; } case 3: } }
    x: for (;;) { switch (k) { case 1: while (true) { { break x; } } case 3: } }
    x: for (;;) { switch (k) { case 1: while (true) { if (k > 1) { break x; } } case 3: } }
    x: for (;;) { switch (k) { case 1: while (true) { if (k > 1) { break x; } else { break; } } case 3: } }
    x: for (;;) { switch (k) { case 1: while (true) break x; case 3: } }
    x: for (;;) { switch (k) { case 1: while (true) { try { break x; } finally { } } case 3: } }
    x: for (;;) { switch (k) { case 1: for (int i = 0; i < 3; i++) { break x; } case 3: } }
    x: for (;;) { switch (k) { case 1: for (int i = 0; i < 3; i++) { continue x; } case 3: } }
    x: for (;;) { switch (k) { case 1: switch (k) { case 1: break x; default: break x; } case 3: } }
    x: for (;;) { switch (k) { case 1: switch (k) { case 1: continue x; default: continue x; } case 3: } }
    x: for (;;) { switch (k) { case 1: { break x; } case 3: } }
  }
  int g() {
    switch (k) { case 1: switch (k) { case 1 -> { return 1; } default -> { return 2; } } case 2: g(); }
    switch (k) { case 1: switch (k) { case 1: return 1; default: return 2; } case 2: g(); }
    switch (k) { case 1: switch (k) { } case 2: g(); }
    return 1;
  }
}
