class A {
  int f() {
    a(
        b,
        keyValue.key
            .get()); // 0not migrated since not accessed, should still be in legacy format:
                     // [timestamp(8)][value], with 1 byte of varint, but without headers
    a();
    a(
        b,
        keyValue.key
            .get()); // 1not migrated since not accessed, should still be in legacy format:
    // [timestamp(8)][value], with 1 byte of varint, but without headers
    x(
        "aaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            + " aaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    a(
        b,
        keyValue.key
            .get()); // 2not migrated since not accessed, should still be in legacy format:
                     // [timestamp(8)][value], with 1 byte of varint, but without headers
    a(
        b,
        keyValue.key
            .get()); // 3not migrated since not accessed, should still be in legacy format:
                     // [timestamp(8)][value], with 1 byte of varint, but without headers
    if (x) {
      a(
          b,
          keyValue.key
              .get()); // 4not migrated since not accessed, should still be in legacy format:
                       // [timestamp(8)][value], with 1 byte of varint, but without headers
      a();
      a();
    }
    x(
        "aaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            + " aaaaaaaaaaaaaaaaaaa"
            + " aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"); // 6not migrated since not accessed, should still be in legacy format: [timestamp(8)][value], with 1 byte of varint, but without headers
  }

  int
      b; // 5not migrated since not accessed, should still be in legacy format:
         // [timestamp(8)][value], with 1 byte of varint, but without headers
}
