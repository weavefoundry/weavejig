class A {
  int f() {
    a(
        keyValue
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        k.key); // not migrated since not accessed, should still be in legacy format:
                // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        keyVal
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        this
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        keyValue
            .key
            .z); // not migrated since not accessed, should still be in legacy format:
                 // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        KeyValue
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        xeyValue
            .Key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    int a =
        keyValue
            .key; // not migrated since not accessed, should still be in legacy format:
                  // [timestamp(8)][value], with 1 byte of varint, but without headers
    return keyValue
        .key; // not migrated since not accessed, should still be in legacy format:
              // [timestamp(8)][value], with 1 byte of varint, but without headers
    a =
        b
            + keyValue
                .key; // not migrated since not accessed, should still be in legacy format:
                      // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        b,
        keyValue
            .keyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy);
    a(
        keyValue
            .keyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy);
    a =
        keyValue
            .keyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy;
    if (keyValue
        .key) { // not migrated since not accessed, should still be in legacy format:
                // [timestamp(8)][value], with 1 byte of varint, but without headers
      a();
    }
    foo.bar =
        1; // not migrated since not accessed, should still be in legacy format:
           // [timestamp(8)][value], with 1 byte of varint, but without headers
    foo.bar(
        foo.bar, // not migrated since not accessed, should still be in legacy format:
                 // [timestamp(8)][value], with 1 byte of varint, but without headers
        b);
  }

  @A(
      keyValue
          .key) // not migrated since not accessed, should still be in legacy format:
                // [timestamp(8)][value], with 1 byte of varint, but without headers
  int x = keyValue.key;
}

class B {
  void f() {
    a(
        kk.key); // not migrated since not accessed, should still be in legacy format:
                 // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        kkk.key); // not migrated since not accessed, should still be in legacy format:
                  // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        kkkk.key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        kkkkk
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        kkk.key
            .key); // not migrated since not accessed, should still be in legacy format:
                   // [timestamp(8)][value], with 1 byte of varint, but without headers
    return kkk.key; // not migrated since not accessed, should still be in legacy format:
                    // [timestamp(8)][value], with 1 byte of varint, but without headers
  }
}
