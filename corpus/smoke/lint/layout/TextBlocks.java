package layout;

class TextBlocks {
  String a = """
      on the line of the variable
      """;

  String b =
      """
      on a line of its own
      """;

  String c =
      """
      the quotes that close it are too far in
          """;

  String d =
      """
      the quotes that close it are on the last line of text""";

  String e =
          """
      the quotes that open it are too far in
      """;

  String f = call("""
      an argument on the line of the call
      """);

  String g =
      call(
          """
          an argument on a line of its own
          """);

  String h =
      call(
          """
          an argument, closed too far out
      """);

  String i = """
      joined to another string
      """ + "x";

  String j =
      """
      then a call
      """.strip();

  String k =
      """
      then a call on the next line
      """
          .strip();

  String call(String text) {
    String local = """
        in a method
        """;
    String other =
        """
        in a method, on a line of its own
        """;
    return text + local + other;
  }
}
