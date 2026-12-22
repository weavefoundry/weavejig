package layout;

class CurlyBlocks {
  void m(int x) {
    { x++; }
    {
      x++; }
    {
      x++;
    } x++;
    { }
    {} x++;
    l: { x++; }
    switch (x) {
      case 1: { x++; }
      case 2: x++; { x++; }
      case 3: { x++; } { x--; }
      case 4: {
        x++; }
      case 5: x++; {
        x++; }
      case 6: {
      } {
        x++; }
      default: x++; { x++; }
    }
    int y = switch (x) {
      case 1: {
        yield 1; }
      case 2: { yield 2; } 
      case 3: {
        x++; } yield 3;
      case 4: {
        x++;
      } yield 4;
      default: yield 5;
    };
    y = switch (x) {
      case 1 -> {
        yield 1; }
      case 2 -> { yield 2; } 
      case 4 -> {
        yield 4;
      } default -> 5;
    };
    switch (x) {
      case 1: {
        x++; }
      case 2: {
        x++;
      } break;
      case 4 :
    }
    Runnable r = () -> { { x(); } };
    Runnable r2 = () -> { synchronized (this) { x(); } };
    if (x > 0) { { x++; } }
  }
  static void x() { }
}
