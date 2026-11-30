class TextBlockWhiteSpace {
  String emSpaces =
      """
      a
        b
      """;

  String mixed =
      """
          a
      b
      """;

  String ideographic =
      f(
          """
          a
          　b
          """,
          1);

  String noBreak =
      """
       a
      b
      """;
}
