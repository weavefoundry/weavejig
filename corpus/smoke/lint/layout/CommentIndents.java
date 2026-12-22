package layout;

    // above the class, too far in
class CommentIndents {
// at the margin, above a field
  int a;

      // too far in, above a field
  int b;

  // level with the field below
  int c;

  /* a block comment, level */
  int d;

      /* a block comment, too far in */
  int e;

  /*
   * several lines, level
   */
  int f;

    /*
     * several lines, too far in
     */
  int g;

  int h; // trailing, never looked at

  void statements(int x) {
      // too far in, above a statement
    x++;
    // level with the statement
    x--;
  // too far out, above a statement
    x++;

    if (x > 0) {
      // level with what is in the block
      x++;
        // too far in, in the block
      x--;
      // the last thing in the block
    }

    if (x > 1) {
      x++;
    // level with the brace, at the end of a block
    }

    if (x > 2) {
      x++;
        // too far in, at the end of a block
    }

    while (x > 0) {
      x--;
      // after the last statement, level with it
    }

    switch (x) {
      case 1:
        x++;
        // fall through, level with the statement above
      case 2:
        x--;
      // level with the case below
      case 3:
        break;
          // too far in, before a default
      default:
        // level with what is in the default
        break;
    }

    try {
      x++;
    // before a catch, level with the brace
    } catch (RuntimeException e) {
      // only a comment in the block
    } finally {
        // only a comment, too far in
    }

    do {
      x++;
    // before the while of a do
    } while (x < 10);

    int y = x
        // a comment in the middle of a statement
        + 1;
    call(
        // a comment before an argument
        y,
      // a comment before an argument, too far out
        x);
    // the last comment of the method
  }

  void empty() {
    // only a comment
  }

  void emptyFar() {
        // only a comment, too far in
  }

  void emptyOut() {
  // only a comment, level with the brace
  }

  void call(int a, int b) {}

  // before the end of the class
}
// after the class
