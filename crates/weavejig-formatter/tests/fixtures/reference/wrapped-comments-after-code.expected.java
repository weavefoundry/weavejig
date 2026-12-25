class A {
  int f() {
    foo(); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
           // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
    foo(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                                              // aaaaaaaa
    foo(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbb); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaa
    foo(
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbb); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                                  // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    foo(
        x,
        responseFuture
            ::isDone); // We should try to flush the produce, but expire it instead without sending
                       // anything
    int x =
        1; // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
           // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
    int x =
        f(
            1); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
    x =
        f(
            1); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
    return a
        + bbbbbbbbbbbbbbbbbbbbbbb; // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                                   // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa
                                   // aaaaaaaaaaaaa aaaaaaaa
    x.y(a)
        .z(b)
        .c(
            d); // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
    x.y(a)
        .z(b)
        .c(
            d, // aaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
               // aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaa aaaaaaaaaaaaa aaaaaaaa
            e);
    assertEquals(
        null,
        legacyFormatStore.get(
            keyValue.key
                .get())); // not migrated since not accessed, should still be in legacy format:
                          // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        b,
        keyValue.key
            .get()); // not migrated since not accessed, should still be in legacy format:
                     // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        keyValue.key
            .get()); // not migrated since not accessed, should still be in legacy format:
                     // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        b,
        keyValue
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        b,
        !rst
            .getRight()); // not migrated since not accessed, should still be in legacy format:
                          // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(b, c, rst.getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry
    a(
        b,
        c,
        rst.getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry ccccccc
    a(
        b,
        c,
        rst.getRight(
            a)); // Pair.object2 means OK or not, Triple.right value means needRetry ccccccc
    a(
        b,
        c,
        rst.a()
            .getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry
                          // ccccccc
    a(
        b, c,
        rst.a); // Pair.object2 means OK or not, Triple.right value means needRetry cccccccccccccccc
    a(
        b, c,
        a.b
            ::new); // Pair.object2 means OK or not, Triple.right value means needRetry
                    // cccccccccccccccc
  }
}
