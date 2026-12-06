package com.example.smoke.lint.takeover;

class ArrayElementsOverLines {
  String[] a = {
    "x",
    "a" +
        "b" +
        "c"
  };
  Object[] b = {
    1,
    foo()
        .bar()
        .baz()
  };
  Object[][] c = {
    {1},
    {
      2,
      3
    }
  };
  Object[] d = {
    1,
    cond
        ? 2
        : 3
  };
  Object[] e = {
    1,
    new Object() {
      int x;
    }
  };
  Object[] f = {
    1,
    (Object)
        "x"
  };
  Object[] g = {
    1,
    x ->
        x
  };
  Object[] h = {
    1,
    foo(
        2)
  };
  Object[] i = {
    1,
    a
        [2]
  };
  Object[] j = {
    1,
    -
        2
  };
  Object[] k = {
    1,
    a.
        b
  };
  Object[] l = {
    1,
    a
        instanceof
        String
  };
  Object[] m = {
    1,
    new int[] {
      1
    }
  };
  Object[] n = {
    1,
    (
        2)
  };
  Object[] o = {
    1,
    String
        ::valueOf
  };
  Object[] p = {
    1,
    a = 
        2
  };
  Object[] q = {
    1,
    a
        ++
  };
  Object[] r = {
    1,
    new
        Foo(1,
        2)
  };
  Object[] s = {
    1,
    int[]
        .class
  };
}
