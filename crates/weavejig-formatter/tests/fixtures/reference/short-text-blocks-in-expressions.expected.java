class A {
  String s =
      foo +
"""
""";
  String s =
      foo + a +
"""
""";
  String s =
      foo + a +
"""
"""
          + foooooo;
  String s =
      foo + a +
"""
x\
"""
          + foooooo;
  String s =
      a +
"""
"""
          + 1;
}

class B {
  String s =
"""
"""
          + a + b;
  String[] s = {
"""
""",
    a, b
  };
  String[] s = {
    a,
"""
""",
    b
  };
  String s =
      f(
"""
""",
          a, b);
}
