package com.example.smoke.lint.takeover;

/** Probes of the rules about commas and semicolons that end lists. */
public class Commas {
  int[] none = {1, 2, 3};
  int[] oneLine = {1, 2, 3,};
  int[] trailing = {
    1,
    2,
  };
  int[] missing = {
    1,
    2
  };
  int[][] nested = {
    {1, 2},
    {3, 4}
  };
  int[][] nestedTrailing = {
    {1, 2,},
    {3, 4},
  };
  int[] empty = {};
  int[] emptyComma = {,};
  int[] closesWithLast = {
    1,
    2};
  int[] opensWithFirst = {1,
    2
  };
  String[] created = new String[] {
    "a",
    "b"
  };

  @SuppressWarnings({"a", "b",})
  int annotated;

  @SuppressWarnings({
    "a",
    "b"
  })
  int annotatedMissing;

  enum Plain { A, B }

  enum Trailing { A, B, }

  enum TrailingLines {
    A,
    B,
  }

  enum WithBody {
    A,
    B,
    ;

    void m() {}
  }

  enum Semicolon { A, B; }

  enum SemicolonLines {
    A,
    B;
  }

  enum CommaSemicolon { A, B,; }

  enum OnlySemicolon { ; }

  enum Members {
    A;

    int x;
  };

  class Inner {
    int a;;

    void m() {};

    Inner() {};

    class Deeper {};

    static {};

    {};
  };

  interface Marker {};

  record Pair(int a, int b) {};

  @interface Note {};

  void resources() throws Exception {
    try (AutoCloseable a = null) {}
    try (AutoCloseable a = null;) {}
    try (AutoCloseable a = null; AutoCloseable b = null;) {}
    try (AutoCloseable a = null;
        AutoCloseable b = null;
    ) {}
    try (AutoCloseable a = null; AutoCloseable b = null) {}
  }
};

class After {};

enum Outer { A };

interface Last {};
