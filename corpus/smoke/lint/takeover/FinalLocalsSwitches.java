package com.example.smoke.lint.takeover;

class FinalLocalsSwitches {
  void a(int c, boolean q) {
    int x;
    switch (c) {
      case 1:
        x = 1;
        break;
      case 4:
        if (q) {
          x = 2;
        } else {
          x = 3;
        }
        break;
      default:
        x = 4;
    }
    if (q) {
      x += 5;
    }
    use(x);
  }
  void b(int c, boolean q) {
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
  void c(int c, boolean q) {
    int x;
    switch (c) {
      case 4:
        if (q) {
          x = 2;
        } else {
          x = 3;
        }
        break;
      default:
        x = 4;
    }
    x += 5;
    use(x);
  }
  void d(int c, boolean q) {
    int x;
    if (q) {
      x = 2;
    } else {
      x = 3;
    }
    if (q) {
      x += 5;
    }
    use(x);
  }
  void e(int c, boolean q) {
    int x;
    switch (c) {
      case 4:
        if (q) {
          x = 2;
        } else {
          x = 3;
        }
        break;
      default:
        x = 4;
    }
    if (q) {
      x = 5;
    }
    use(x);
  }
  void f(int c, boolean q) {
    int x;
    switch (c) {
      case 4:
        if (q) {
          x = 2;
        } else {
          x = 3;
        }
        break;
      case 5:
        x = 4;
        break;
      default:
        x = 4;
    }
    if (q) {
      x = 5;
    }
    use(x);
  }
  void g(int c, boolean q) {
    int x;
    switch (c) {
      case 4:
        if (q) {
          x = 2;
        } else {
          x = 3;
        }
        break;
      default:
        x = 4;
    }
    if (q) {
      use(1);
    } else {
      x = 5;
    }
    use(x);
  }
  void use(int x) {}
}
