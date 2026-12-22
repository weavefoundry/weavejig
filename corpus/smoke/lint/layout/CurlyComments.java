package layout;

class CurlyComments {
  void m(int x) {
    if (x > 0) {
      x++;
    } // c
    else {
      x--;
    }
    if (x > 0) {
      x++;
    } /* c */
    else {
      x--;
    }
    if (x > 0) {
      x++;
    }
    // c
    else {
      x--;
    }
    if (x > 0) {
      x++;
    }
    /* c */ else {
      x--;
    }
    try {
      x++;
    } // c
    finally {
      x--;
    }
    do {
      x++;
    } // c
    while (x > 0);
    if (x > 0) {
      x++;
    } /* c */ else {
      x--;
    }
    if (x > 0) {} // c
    else {}
    if (x > 0) { x++; } // c
    else { x--; }
    if (x > 0) {
      x++; } // c
    else { x--; }
    while (x > 0) {
      x++; } // c
    while (x > 0) {
    } // c
    while (x > 0) { } // c
    while (x > 0) {} /* c */ x++;
  }
  void n()
  {}
  void o()
  { }
  void p() {}
}
