package pmd;

/** Probes for the rule UnusedLabel. */
class UnusedLabel {
  void labels() {
    a:
    {
      f();
    }
    b:
    {
      break b;
    }
    c:
    for (; ; ) {
      break;
    }
    d:
    for (; ; ) {
      break d;
    }
    e:
    for (; ; ) {
      continue e;
    }
    g:
    for (; ; ) {
      h:
      for (; ; ) {
        break g;
      }
    }
    k:
    {
    }
    k:
    {
      break k;
    }
    l:
    {
      m:
      {
        break l;
      }
    }
    n:
    f();
  }

  void nested() {
    q:
    for (; ; ) {
      r:
      for (; ; ) {
        s:
        switch (f()) {
          case 1:
            break s;
          case 2:
            continue q;
          default:
            break;
        }
      }
    }
    t:
    while (f()) {
      Runnable r =
          () -> {
            for (; ; ) {
              break;
            }
          };
    }
    u: /* a comment */
    do {
      if (f()) continue;
    } while (f());
  }
}
