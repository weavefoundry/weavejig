class A0 {
  void f() {
    g(
        new Object[] {
          "bbbb",
          {
            22, ccc, "a", 3 + 4, ccc, {-1, e.f, 22}, e.f, 22, null,
          },
          -1,
          "bbbb"
        });
  }
}

class A1 {
  Object[] a = {
    e.f, "bbbb",
  };
}

class A2 {
  void f() {
    Object[] a = {};
  }
}

class A3 {
  Object[][] a = new Object[][] {3 + 4, "bbbb"};
}

class A4 {
  void f() {
    Object[] a = {"xxxxxxxxxxxxxxxxxxxxxxxxxxxxx", 3 + 4, 22};
  }
}

class A5 {
  Object[] a = {
    "bbbb", e.f, d(), d(), {}, "xxxxxxxxxxxxx",
  };
}

class A6 {
  Object[][] a =
      new Object[][] {
        e.f,
        {"a", "bbbb", 3 + 4, "a", "bbbb", -1, {null, ccc}, d()},
        ccc,
        {},
        22,
        {1, /*0*/ -1, "a", 1, 3 + 4, {"xxxxxxxxxxxxxxxxxxx", null, "bbbb"}, 1, null, "a"}
      };
}

class A7 {
  Object[][] a =
      new Object[][] {
        {}, -1, 22, "bbbb", // c
        "bbbb", 22
      };
}

class A8 {
  Object[] a = {
    null,
    "a",
    -1,
    "bbbb",
    {
      3 + 4,
      null,
      {3 + 4},
      3 + 4, // t
      "bbbb",
      d()
    },
    "bbbb",
    -1,
    "bbbb",
    {
      1,
      "xxxxxxxxxxxxxxxxx",
      "bbbb", /* c */
      {null},
      3 + 4,
      3 + 4,
      3 + 4,
      null,
      -1,
      3 + 4,
      {22, e.f, null},
      {1}
    }, // t
    {"bbbb", e.f, -1, -1, "xxxxxxxxxxxxxxxxxxx", 1, e.f, ccc},
    -1,
    "bbbb",
  };
}

class A9 {
  void f() {
    Object[] a = {
      ccc,
      {},
      "xxxxxxxxxxxxxxxxxxxxxxxxx",
      {null, 22, d()},
      d(),
      ccc,
      null,
      -1, // t
      1
    };
  }
}

class A10 {
  Object[][] a =
      new Object[][] {
          /*0*/
        null, "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", "bbbb", 1
      };
}

class A11 {
  Object[] a = {
    -1,
    {
      null,
      ccc,
      -1,
      3 + 4,
      {1, 3 + 4},
      {
        d(), e.f, 1,
      },
      1, /* c */
      e.f,
      "xxxxxxxxxxxx"
    },
  };
}
