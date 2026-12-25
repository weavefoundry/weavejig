class A0 {
  Object[] a = {
    111, 1111, 11111,
    11111, 11, 11,
    11111, 111111, 111111,
  };
}

class A1 {
  void f() {
    g(
        new Object[] {
          {"xxxxxx", b}, 111111111, 111111111,
          {"xxxx", b}, 111, 111111111,
        });
  }
}

class A2 {
  void f() {
    g(
        new Object[] {
          111111111, 111111111, 111111111, "xxxxx", "xxxxxxx",
          111111111, 111111111, 111111, "xxxxxxx", "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
          111111111, 111111, 111111111, "xxxxxxx", "xxxxxxxxxxxxxxxxxx",
          111111111, 111111111, 111111111, "xxxxxxxx", "xxxxxxxxxxxxxxxxxxxxxxx",
        });
  }
}

class A3 {
  Object[] a = {
    {
      "xxxxxxxxxx",
    },
    {
      "xxxxxxxx",
    },
    {
      "xxxxxxx",
    },
    {
      "xxxxxxxxxxxx",
    },
    {
      "xxx",
    },
    {
      "xxxxxxx",
    },
    {
      "x",
    },
    {
      "x",
    },
  };
}

class A4 {
  void f() {
    g(
        new Object[] {
          {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1}, {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1},
          {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1}, {1, 1},
          {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1}, {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1},
        });
  }
}

class A5 {
  Object[] a = {
    ff(yyyyyyyyyyyyyyyyyyyyyyyyyyyyyy), ff(yyyyyyyyyyyy),
    ff(yyyyyyyyyyyyyyyyyyyyyyyyyyyyyy), ff(yyyyyyyyyyyyyyyyyyyyyyyyyyy),
    ff(yyyyyyyyyyyyyyyyyyyyyyyyy), ff(yyyyyyyyyyyyyy),
  };
}

class A6 {
  Object[] a = {
    11, "xxxxxxxxxxx",
    11111111, "xx",
    1111111, "xxxxxxxx",
    11, "xxx",
  };
}

class A7 {
  void f() {
    g(
        new Object[] {
          11, 111111,
          11111, 1111,
        });
  }
}

class A8 {
  Object[] a = {
    {"xxxxxxxxxx", b}, {"xxxxxxxxxxxxxxxxxx", b}, ff(yyyyyyyyy),
    {
      "xxxxxxxxxx",
    },
    "xxxxxxxxxxxxxxx",
    {"xxxxxxxxxxxxxxxxxxxxxxxxxxxx", b}, {"xxxxxxx", b}, ff(y),
    {
      "xxxxxxxxxxxxxxxxxxx",
    },
    "xxxxxxxxxxxxxxxx",
    {"xxx", b}, {"xx", b}, ff(y),
    {
      "xxxxxxxxxxxxxxxxxxxxxxxx",
    },
    "xxxxx",
    {"x", b}, {"xxx", b}, ff(yyyyyyyyyyyyyyyyyyyyyy),
    {
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    },
    "xxxx",
  };
}

class A9 {
  Object[] a = {
    111111111, "xxxxxxxxxxxxxxx",
    111111111, "xxxxxxxxxxxxxxxx",
    111111111, "xxxxxxxxxxxxxxxxxxxxxxx",
    111111111, "xxxxxxxxxxxxxxxxxxxxxxxxx",
  };
}

class A10 {
  void f() {
    g(
        new Object[] {
          ff(yyyyy), ff(yyyyyy), ff(yyyyyyyyyyyy), ff(yyyyyyyyyyy),
          ff(yyyyyyyy), ff(yyyyyyyyyyyy), ff(yyyyyyyyyyy), ff(yyyyyyyyy),
          ff(yyyyyyy), ff(yyyyyyyyy), ff(yyyyyyyyy), ff(yyyyyyy),
        });
  }
}

class A11 {
  void f() {
    g(
        new Object[] {
          a + b, {"xxxxxx", b}, a + b,
          a + b, {"xx", b}, a + b,
          aaa + bbb, {"x", b}, a + b,
          aa + bb, {"xxxxx", b}, aa + bb,
        });
  }
}
