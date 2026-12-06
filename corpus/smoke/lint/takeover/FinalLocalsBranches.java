package com.example.smoke.lint.takeover;

class FinalLocalsBranches {
  void h(int c, boolean q) {
    int x;
    if (q) {
      x = 2;
    } else {
      x = 3;
    }
    if (q) {
      use(1);
    } else {
      x = 5;
    }
    use(x);
  }
  void i(int c, boolean q) {
    int x;
    x = 1;
    if (q) {
      use(1);
    } else {
      x = 5;
    }
    use(x);
  }
  void j(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x;
      switch (c) {
        case 1:
          x = 1;
          break;
        default:
          x = 4;
      }
      if (q) {
        x += 5;
      }
      use(x);
    }
  }
  void k(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x;
      x = 1;
      if (q) {
        x += 5;
      }
      use(x);
    }
  }
  void l(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x;
      if (c == 1) {
        x = 1;
      } else {
        x = 2;
      }
      if (q) {
        x += 5;
      }
      use(x);
    }
  }
  void m(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x;
      if (c == 1) {
        x = 1;
      } else {
        x = 2;
      }
      x += 5;
      use(x);
    }
  }
  void n(int c, boolean q) {
    int x;
    if (c == 1) {
      x = 1;
    } else {
      x = 2;
    }
    if (q) {
      use(1);
    } else if (c == 2) {
      x = 5;
    }
    use(x);
  }
  void o(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x;
      if (c == 1) {
        x = 1;
      } else {
        x = 2;
      }
      while (q) {
        x = 5;
      }
      use(x);
    }
  }
  void p(int c, boolean q) {
    if (q) {
      use(1);
    } else {
      int x = 1;
      if (q) {
        x = 5;
      }
      use(x);
    }
  }
  void use(int x) {}
}
