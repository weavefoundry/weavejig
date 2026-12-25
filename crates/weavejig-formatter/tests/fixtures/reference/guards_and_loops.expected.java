class Fixture {
  class V {
    void f() {
      switch (o) {
        case Integer i when i > 0:
        case Integer i
        when i > 1:
          {
          }
        case Integer i
        when i > 2:
          {
            a();
          }
        case Integer i
        when i > 3:
          a();
          b();
        case Integer i when i > 4: // c
        case Integer i when i > 5: // c
          foo();
        case Integer i
        when (i > 6):
          return;
        case Integer i when i > 7:
        case Integer i
        when i > 8 && iiiiiiiiiiiiiiiiiiiiiiiiiiiii > jjjjjjjjjjjjjjjjjjjjjjjjj || kkkkkkkkkkkkkk:
          foo();
        case Integer i
        when i > 9 && iiiiiiiiiiiiiiiiiiiiiiiiiiiii > jjjjjjjjjjjjjjjjjjjjjjjjj || kkkkkkkkkkkkkk:
        case Integer i:
          foo();
        case Integer i when i > 11:
      }
      x =
          switch (o) {
            case Integer i
            when i > 0:
              yield 1;
            default:
              yield 2;
          };
    }
  }

  class W {
    void f() {
      do x++;
      while (x < 0);
      if (a) do x++; while (x < 0);
      if (a) x();
      else do x++; while (x < 0);
      if (a) x();
      else
        do {
          x++;
        } while (x < 0);
      if (a) x();
      else while (x < 0) x++;
      while (a) do x++; while (x < 0);
      for (; ; ) do x++; while (x < 0);
      if (a) x();
      else if (b) do x++; while (x < 0);
      else y();
      if (a) {
        x();
      } else do x++; while (x < 0);
      a:
      do x++;
      while (x < 0);
      if (a) x();
      else
        do xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx();
        while (xxxxxxxxxxxxxxx < 0);
      x =
          () -> {
            do x++;
            while (x < 0);
          };
      do if (a) b();
      while (x < 0);
      do do b(); while (a);
      while (x < 0);
    }
  }
}
