class AssignmentInOperand {
  int f;
  int[] a;
  int g(int x) { return x; }
  void m(int i, int j, boolean b) {
    int x;
    if ((x = g(1)) == 3) {}
    if (b = true) {}
    while ((x = g(2)) != 0) {}
    while (i-- > 0) {}
    do {} while (++i < 3);
    for (int k = 0; (x = g(k)) < 3; k++) {}
    for (int k = 0; k < 3; k = k + 1) {}
    for (int k = 0; k++ < 3;) {}
    switch (x = g(3)) { default: }
    switch (i++) { default: }
    g(i++);
    g(x = 3);
    g(-(x = 3));
    a[i++] = 3;
    a[i] = j++;
    x = j++;
    x = j = 3;
    x = (j = 3) + 1;
    x = j++ + 1;
    x = -j++;
    int y = j++;
    int z = (j = 2);
    int w = j++ + 2;
    f = i > 0 ? j++ : 3;
    f = (x = 3) > 0 ? 1 : 2;
    boolean c = (x = 3) > 0;
    c = !(b = false);
    i++;
    ++i;
    x += j++;
    x += (j = 2);
    this.f = j--;
    g(a[i++]);
    Runnable r = () -> i2 = 3;
    java.util.function.IntSupplier s = () -> j2++;
    assert (x = 3) > 2;
    if (i++ > 0 && (x = 2) > 1) {}
    if (g(i++) > 0) {}
    while (g(x = 1) > 0) {}
    x = g(i) + (i += 2);
    y = (int) i++;
    synchronized (a = new int[0]) {}
    for (;;) { if (a[i++] == 0) break; }
  }
  int i2, j2;
  int r1(int i) { return i++; }
  int r2(int i) { return f = i; }
  int r3(int i) { return (f = i) + 1; }
  void t(int i) { throw new RuntimeException("" + i++); }
  String u(int i) { return "" + (i = 3); }
}
