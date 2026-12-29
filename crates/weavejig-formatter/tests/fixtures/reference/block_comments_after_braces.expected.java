class T {
  /* 0 */
  int c;

  static {
      /* 1 */
    a();
  }

  {
      /* 1 */
    a();
  }

  T() {
    /* 1 */
    a();
  }

  void a() {
    /* 1 */
    a();
    if (a) {
        /* 2 */
      a();
    } else {
        /* 2 */
      b();
    }
    if (a) {
      /* 2 */
    }
    if (a) {
      /* 2 */
    }
    if (a) {
      /* 2 */
    } else {
      /* 3 */
    }
    try {
        /* 2 */
      a();
    } catch (E e) {
        /* 2 */
      b();
    } finally {
        /* 2 */
      c();
    }
    while (a) {
        /* 2 */
      a();
    }
    for (; ; ) {
        /* 2 */
      a();
    }
    for (A a : b) {
        /* 2 */
      a();
    }
    do {
        /* 2 */
      a();
    } while (b);
    synchronized (a) {
        /* 2 */
      a();
    }
    {
        /* 2 */
      a();
    }
    x =
        a -> {
            /* 2 */
          a();
        };
    foo(a -> {
        /* 2 */
      a();
    });
    foo(a -> {
      /* 2 */
    });
    foo(a -> { // b
      a();
    });
    foo(a -> {
      a(); /* c */
    });
    new A() {
      /* 4 */
      int c;
    };
    new A() {
      /* 4 */
    };
    switch (a) {
      /* 2 */
      case 1:
        {
            /* 2 */
          a();
        }
      case 2:
    }
    switch (a) {
      /* 2 */
      case 1 -> {
          /* 2 */
        a();
      }
    }
    foo:
    {
        /* 2 */
      a();
    }
  }

  int[] a = {
      /* 1 */
    1, 2
  };
  int[] a = {
    /* 1 */
  };
  int[] a = {
    /* 1 */
  };
  int[] a = {
    /* 1 */
    1, 2
  };
  int[] a = { // a
    1, 2
  };
  int[] a =
      new int[] {
          /* 1 */
        1, 2
      };
  int[] a = {1, /* 1 */ 2};
  int[] a = {1, /* 1 */ 2};
  int[] a = {1 /* 1 */, 2};
  int[] a = {
    1, 2,
    /* 1 */
  };
  int[] a = {
    1, 2 // 1
  };
  int[][] a = {{1, 2 /* 1 */}, {2}};

  @A({
      /* 1 */
    1, 2
  })
  int y;

  @A({1, 2 /* 1 */})
  int y;

  @A(b = {1, 2 /* 1 */})
  int y;

  @A(b = {1, 2} /* 1 */)
  int y;
}

@interface X {
  /* 0 */
  int a();
}

interface X {
  /* 0 */
  int a();
}

interface X {
  /* 0 */
}

enum X {
  /* 0 */
  A
}

enum X {
  /* 0 */
  A;
}

enum X {
  A {
    /* 0 */
    int c;
  }
}

record X() {
  /* 0 */
  int a() {}
}
