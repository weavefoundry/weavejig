class OneStatementPerLineEnums {
  enum A1 { X; int f; }
  enum A2 { X, ; int f; }
  enum A3 { ; int f; }
  enum A4 { X, Y; int f; }
  enum A5 { X(); int f; }
  enum A6 { X { }; int f; }
  enum A7 { X, Y, ; int f; }
  enum A8 { X
    ; int f; }
}
