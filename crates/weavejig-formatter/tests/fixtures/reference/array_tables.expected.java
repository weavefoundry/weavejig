class Fixture {
  class Arr {
    String[][] a = {
      {HELP, "-h"},
      {SUPERVISE},
      {VERBOSE, "-v"},
    };
    String[][] b = {
      {HELP, "-h"},
      {SUPERVISE},
      {VERBOSE, "-v"}
    };
    String[][] c = {
      {SUPERVISE}, {VERBOSE},
    };
    String[][] d = {
      {SUPERVISE, B},
      {VERBOSE, C},
    };
    String[][] e =
        new String[][] {
          new String[] {"node01", "node02"},
          new String[] {"node03"},
        };
    String[][] f =
        new String[][] {
          new String[] {"node01", "node02"},
          new String[] {"node03", "x"},
        };
    String[][] g =
        new String[][] {
          new String[] {"node01"}, new String[] {"node03"},
        };
    Object[] h = {
      foo(a, b), foo(c),
    };
    Object[] i = {
      foo(a), foo(c),
    };
    Object[] j = {
      a, b,
      c, d,
    };
    Object[] k = {
      a, b, c,
    };
    Object[] l = {
      a, b, c,
    };
    Object[] m = {
      a, {b, c}, d,
    };
  }

  class Arr {
    Object[][] a = {
      {A}, {B, C},
    };
    Object[][] b = {
      {}, {B, C},
    };
    Object[][] c = {
      {A, B},
      {},
    };
    Object[][] d = {
      {A}, {B, C}, D,
    };
    Object[][] e = {
      {}, {B},
    };
    Object[][] f = {
      new Object[] {A}, {B, C},
    };
    Object[][] g = {
      new Object[2], {B, C},
    };
    Object[][] h = {
      {A}, {B, C},
      {A}, {B, C},
    };
    Object[][] i = {
      {A}, {B, C}, {A},
    };
    Object[][] j = {{A}, {B, C}};
    Object[][] k = {{A}, {B, C}};
    Object[][] l = {{A, B}, {C}, {D}};
    Object[][] m = {
      {{A, B}},
      {C},
    };
  }

  class Arr {
    void f() {
      {
        E[] elInterpreters =
            new E[] {
              // First call will trigger
              new ELInterpreterWrapper(true, "TagSetters"),
              new ELInterpreterWrapper(false, "Default"),
              // Uncomment
            };
        E[] elInterpreters =
            new E[] {
              new ELInterpreterWrapper(true, "TagSetters"),
              new ELInterpreterWrapper(false, "Default"),
              // Uncomment
            };
        E[] elInterpreters =
            new E[] {
              // First call will trigger
              new ELInterpreterWrapper(true, "TagSetters"),
              new ELInterpreterWrapper(false, "Default"),
            };
        E[] elInterpreters =
            new E[] {
              new ELInterpreterWrapper(true, "TagSetters"),
              new ELInterpreterWrapper(false, "Default"),
            };
        E[] elInterpreters =
            new E[] {
              new ELInterpreterWrapper(true, "TagSetters"),
              new ELInterpreterWrapper(false, "Defaultxx"),
            };
      }
    }
  }

  class Arr {
    Object[][] a = {
      {{A}}, {C},
    };
    Object[][] b = {
      {{{A, B}}},
      {C},
    };
    Object[][] c = {
      {{A}, {B}},
      {C},
    };
    Object[][] d = {
      {f(A, B)}, {C},
    };
    Object[][] e = {
      {new int[] {A, B}},
      {C},
    };
    Object[][] f = {
      new int[][] {{A, B}},
      new int[][] {{A}},
    };
    Object[][] g = {
      new int[][] {{A}}, new int[][] {{A}},
    };
    Object[][] h = {
      {
        A,
      },
      {C},
    };
    Object[][] i = {
      {
        new A() {
          int a, b;
        }
      },
      {C},
    };
    Object[][] j = {
      {A + B}, {C},
    };
    Object[][] k = {
      {{}}, {C},
    };
    Object[][] l = {
      {{}, {}}, {C},
    };
    Object[][] m = {
      {{A, B}},
      {{C}},
    };
    Object[][] n = {
      {
        {
          A,
        }
      },
      {{C}},
    };
    Object[][] o = {
      new int[][] {
        A,
      },
      new int[][] {{A}},
    };
  }

  class Arr {
    Object[][] a = {
      {{}, A}, {C},
    };
    Object[][] b = {
      {A, {}}, {C},
    };
    Object[][] c = {
      {{A}, {}}, {C},
    };
    Object[][] d = {
      {f(new int[] {A, B})}, {C},
    };
    Object[][] e = {
      {{}, {}, {}}, {C},
    };
    Object[][] f = {
      {
        A -> {
          f(a, b);
        }
      },
      {C},
    };
    Object[][] g = {
      {new int[] {}, new int[] {}}, {C},
    };
    Object[][] h = {
      {(new int[] {A, B})}, {C},
    };
    Object[][] i = {
      {{}, new int[] {}}, {C},
    };
    Object[][] j = {
      {{{}, A}}, {C},
    };
    Object[][] k = {
      {{{}}, {{}}}, {C},
    };
    Object[][] l = {
      {new int[] {}, A}, {C},
    };
    Object[][] m = {
      {
        {},
      },
      {C},
    };
    Object[][] n = {
      {f(a), f(b)},
      {C},
    };
    Object[][] o = {
      {new int[] {A}}, {C},
    };
    Object[][] p = {
      {{A}, B},
      {C},
    };
  }

  public final class Pad {
    static final String[] padding = {
      "",
      " ",
      "  ",
      "   ",
      "    ",
      "     ",
      "      ",
      "       ",
      "        ",
      "         ",
      "          ",
      "           ",
      "            ",
      "             ",
      "              ",
      "               ",
      "                ",
      "                 ",
      "                  ",
      "                   ",
      "                    "
    };
  }

  class Th {
    void f() {
      ELInterpreter[] a =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"), new ELInterpreterWrapper(false, "Defau"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"), new ELInterpreterWrapper(false, "Defaul"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Defaultx"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Defaultxy"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"), new ELInterpreterWrapper(false, "Defau"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"), new ELInterpreterWrapper(false, "Defaul"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Defaultx"),
          };
      ELInterpreter[] a =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Defaultxy"),
          };
    }
  }
}
