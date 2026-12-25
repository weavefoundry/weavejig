class A {
  Object chain0 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object chain1 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object call2 =
      of(aaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, ddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object call3 =
      of(aaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, ddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object own4 =
      of(bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, ddddddddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object own5 =
      of(bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, ddddddddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object new6 =
      of(new Bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object new7 =
      of(new Bbbbbbbbbbbbbbbbbbbbbbbbb(
              cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object switch8 =
      of(switch (x) {
            case 1 -> 2;
            default -> 3;
          })
          .x();
  Object switch9 =
      of(switch (x) {
            case 1 -> 2;
            default -> 3;
          })
          .x(1)
          .y(2)
          .z(3);
  Object lambda10 =
      of(
              x -> {
                a();
              })
          .x();
  Object lambda11 =
      of(
              x -> {
                a();
              })
          .x(1)
          .y(2)
          .z(3);
  Object lambdae12 =
      of(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object lambdae13 =
      of(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object bin14 =
      of(bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              + ddddddddddddddddddddddddddddd
              - eeeeeeeeeeeeeeeee)
          .x();
  Object bin15 =
      of(bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              + ddddddddddddddddddddddddddddd
              - eeeeeeeeeeeeeeeee)
          .x(1)
          .y(2)
          .z(3);
  Object two16 =
      of(
              x,
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object two17 =
      of(
              x,
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object str18 =
      of("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
          .x();
  Object str19 =
      of("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
          .x(1)
          .y(2)
          .z(3);
  Object cast20 =
      of((Foo)
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object cast21 =
      of((Foo)
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x(1)
          .y(2)
          .z(3);
  Object tern22 =
      of(aaaaaaaaaaaaaaaaaaaaaaaaaaa
              ? bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
              : ccccccccccccccccccccccccccccccccccccc)
          .x();
  Object tern23 =
      of(aaaaaaaaaaaaaaaaaaaaaaaaaaa
              ? bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
              : ccccccccccccccccccccccccccccccccccccc)
          .x(1)
          .y(2)
          .z(3);
  Object class24 =
      of(new Foo() {
            int x;
          })
          .x();
  Object class25 =
      of(new Foo() {
            int x;
          })
          .x(1)
          .y(2)
          .z(3);
  Object arr26 =
      of(new int[] {
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111
          })
          .x();
  Object arr27 =
      of(new int[] {
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111111,
            1111111
          })
          .x(1)
          .y(2)
          .z(3);
  Object noargs28 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb()
              .cccccccccccccccccccc()
              .ddddddddddddddddddddd())
          .x();
  Object noargs29 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb()
              .cccccccccccccccccccc()
              .ddddddddddddddddddddd())
          .x(1)
          .y(2)
          .z(3);
  Object field30 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb
              .cccccccccccccccccccc
              .ddddddddddddddddddddddddddddddddd)
          .x();
  Object field31 =
      of(aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb
              .cccccccccccccccccccc
              .ddddddddddddddddddddddddddddddddd)
          .x(1)
          .y(2)
          .z(3);
  Object par32 =
      of((aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              .ddddddddddddddddddddd(eeeeeeeeeeeeeee)))
          .x();
  Object par33 =
      of((aaaaaaaaaaaaaaaa
              .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
              .ddddddddddddddddddddd(eeeeeeeeeeeeeee)))
          .x(1)
          .y(2)
          .z(3);
  Object chain34 =
      x.of(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object call35 =
      x.of(
              aaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, ddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object own36 =
      x.of(
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, ddddddddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object new37 =
      x.of(
              new Bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object switch38 =
      x.of(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              })
          .x();
  Object lambda39 =
      x.of(
              x -> {
                a();
              })
          .x();
  Object lambdae40 =
      x.of(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object bin41 =
      x.of(
              bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  + ddddddddddddddddddddddddddddd
                  - eeeeeeeeeeeeeeeee)
          .x();
  Object two42 =
      x.of(
              x,
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object str43 =
      x.of(
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
          .x();
  Object cast44 =
      x.of(
              (Foo)
                  aaaaaaaaaaaaaaaa
                      .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                      .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object tern45 =
      x.of(
              aaaaaaaaaaaaaaaaaaaaaaaaaaa
                  ? bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
                  : ccccccccccccccccccccccccccccccccccccc)
          .x();
  Object class46 =
      x.of(
              new Foo() {
                int x;
              })
          .x();
  Object arr47 =
      x.of(
              new int[] {
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111
              })
          .x();
  Object noargs48 =
      x.of(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb()
                  .cccccccccccccccccccc()
                  .ddddddddddddddddddddd())
          .x();
  Object field49 =
      x.of(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb
                  .cccccccccccccccccccc
                  .ddddddddddddddddddddddddddddddddd)
          .x();
  Object par50 =
      x.of(
              (aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeee)))
          .x();
  Object chain51 =
      whens(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object call52 =
      whens(
              aaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, ddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object own53 =
      whens(
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, ddddddddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object new54 =
      whens(
              new Bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object switch55 =
      whens(
              switch (x) {
                case 1 -> 2;
                default -> 3;
              })
          .x();
  Object lambda56 =
      whens(
              x -> {
                a();
              })
          .x();
  Object lambdae57 =
      whens(x ->
              bbbbbbbbbbbbbbbbbbbbbbbbb(
                  cccccccccccccccccccc, dddddddddddddddddddddddddd, eeeeeeeeeeeeeeeee))
          .x();
  Object bin58 =
      whens(
              bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  + ddddddddddddddddddddddddddddd
                  - eeeeeeeeeeeeeeeee)
          .x();
  Object two59 =
      whens(
              x,
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object str60 =
      whens(
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
          .x();
  Object cast61 =
      whens(
              (Foo)
                  aaaaaaaaaaaaaaaa
                      .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                      .ddddddddddddddddddddd(eeeeeeeeeeeeeeeee))
          .x();
  Object tern62 =
      whens(
              aaaaaaaaaaaaaaaaaaaaaaaaaaa
                  ? bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
                  : ccccccccccccccccccccccccccccccccccccc)
          .x();
  Object class63 =
      whens(
              new Foo() {
                int x;
              })
          .x();
  Object arr64 =
      whens(
              new int[] {
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111111,
                1111111
              })
          .x();
  Object noargs65 =
      whens(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb()
                  .cccccccccccccccccccc()
                  .ddddddddddddddddddddd())
          .x();
  Object field66 =
      whens(
              aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb
                  .cccccccccccccccccccc
                  .ddddddddddddddddddddddddddddddddd)
          .x();
  Object par67 =
      whens(
              (aaaaaaaaaaaaaaaa
                  .bbbbbbbbbbbbbbbbbbbbbbbbb(cccccccccccccccccccc)
                  .ddddddddddddddddddddd(eeeeeeeeeeeeeee)))
          .x();
}
