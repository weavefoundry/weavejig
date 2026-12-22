package layout;

class CurlyChains {
  void m(int x) {
    if (x > 0) {} else if (x < 0) {}
    if (x > 0) { x++; } else if (x < 0) {}
    if (x > 0) {
      x++;
    } else if (x < 0) {}
    if (x > 0) {
      x++;
    } else if (x < 0) { }
    if (x > 0) {
      x++;
    } else if (x < 0) {
    }
    if (x > 0) x++; else if (x < 0) {}
    try {} /* c */ finally {}
    try {} // c
    finally {}
    try {
    } // c
    catch (Exception e) {
    } /* c */ finally {
    }
    do {} // c
    while (x > 0);
    do { x++; } /* c */ while (x > 0);
  }
}
