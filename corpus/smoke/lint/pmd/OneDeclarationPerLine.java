package pmd;

class OneDeclarationPerLine {
  int a, b;
  int c; int d;
  int e,
      f;
  @Deprecated
  int g, h;
  void m() {
    int i, j;
    for (int k = 0, l = 0; k < l; k++) {}
    int x = 1,
        y = 2;
  }
}
