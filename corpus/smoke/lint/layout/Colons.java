package layout;

class Colons {
  int m(int x, Object o) {
    switch (x) {
      case 1: break;
      case 2 : break;
      case 3	: break;
      case 4
          : break;
      case 5, 6 : break;
      default : break;
    }
    switch (x) { default: }
    switch (x) { default
      : }
    switch (o) { case String s : break; case Integer i when i > 0 : break; case null, default : break; }
    int y = switch (x) { case 1 : yield 1; default  : yield 2; };
    y = switch (x) { case 1 -> 1; default -> 2; };
    y = x > 0 ? 1 : 2;
    label : for (int i : new int[0]) { }
    assert x > 0 : "m";
    switch (x) { case 1 /* c */: break; case 2 /* c */ : break; case 3 // c
      : break; }
    switch (x) { case 9
: break; }
    return 0;
  }
}
