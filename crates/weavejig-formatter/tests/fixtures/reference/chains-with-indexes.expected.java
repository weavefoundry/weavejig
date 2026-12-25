class C0 {
  Object v =
      (a)
          .stream(1)
              .x
              .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
              .m(1);
}

class C1 {
  Object v =
      longerName
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .stream()
          .stream(1)
          .stream(1)
          .stream(1);
}

class C2 {
  Object v =
      this.m(
          bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
          cccccccccccccccccccc,
          dddddddddddddddddddddddddd,
          eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i]
          .x
          .stream();
}

class C3 {
  Object v =
      longCall(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C4 {
  Object v =
      this.stream().stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .x;
}

class C5 {
  Object v =
      new Foo()
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee).stream()
              .x[i]
              .stream(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  cccccccccccccccccccc,
                  dddddddddddddddddddddddddd,
                  eeeeeeeeeeeeeeeeeeeeeee);
}

class C6 {
  Object v =
      super.x[i]
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C7 {
  Object v =
      (a)
          .stream()
              .x
              .m(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  cccccccccccccccccccc,
                  dddddddddddddddddddddddddd,
                  eeeeeeeeeeeeeeeeeeeeeee);
}

class C8 {
  Object v =
      foo.stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .x
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C9 {
  Object v =
      this.m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .stream()
          .x[i];
}

class C10 {
  Object v =
      x[0]
          .m(1)[i]
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .x[i]
          .stream()
          .m(1);
}

class C11 {
  Object v =
      super.x
          .x[i]
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i];
}

class C12 {
  Object v =
      foo
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i]
          .stream()
          .stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C13 {
  Object v =
      x[0].stream()
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i];
}

class C14 {
  Object v =
      longerName
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .stream();
}

class C15 {
  Object v =
      foo[0]
          .m(1)
          .m(1)[i]
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i]
          .stream()
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C16 {
  Object v =
      foo.stream(
          bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
          cccccccccccccccccccc,
          dddddddddddddddddddddddddd,
          eeeeeeeeeeeeeeeeeeeeeee)
          .stream()
          .stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C17 {
  Object v =
      new Foo()
              .m(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  cccccccccccccccccccc,
                  dddddddddddddddddddddddddd,
                  eeeeeeeeeeeeeeeeeeeeeee)[i]
              .stream(1)
              .stream(
                  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
                  cccccccccccccccccccc,
                  dddddddddddddddddddddddddd,
                  eeeeeeeeeeeeeeeeeeeeeee)
              .m(1)
              .m(1)[i];
}

class C18 {
  Object v =
      x[0].m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee).stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .x[i];
}

class C19 {
  Object v =
      foo.stream(1)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i]
          .stream();
}

class C20 {
  Object v =
      Foo.m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .m(1)[i]
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i];
}

class C21 {
  Object v =
      (a)
          .m(1)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee);
}

class C22 {
  Object v =
      super.m(1).stream().stream(
          bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
          cccccccccccccccccccc,
          dddddddddddddddddddddddddd,
          eeeeeeeeeeeeeeeeeeeeeee);
}

class C23 {
  Object v =
      this.stream(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .stream(1)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .m(1)
          .m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee);
}

class C24 {
  Object v =
      this.m(cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)
          .m(
              bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
              cccccccccccccccccccc,
              dddddddddddddddddddddddddd,
              eeeeeeeeeeeeeeeeeeeeeee)[i];
}
