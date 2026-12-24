class A {
  void m() {
    try (ByteArrayInputStream baos = new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF8));
        UnixLineEndingInputStream in = a()) {}
    try (ByteArrayInputStream baos =
            new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF_8));
        UnixLineEndingInputStream in = a()) {}
    try (ByteArrayInputStream baos =
            new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF__8));
        UnixLineEndingInputStream in = a()) {}
    try (UnixLineEndingInputStream in = a();
        ByteArrayInputStream b =
            new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF_88)); ) {}
    try (UnixLineEndingInputStream in = a();
        ByteArrayInputStream b = new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF_888));
        ByteArrayInputStream b = new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF_8888));
        ByteArrayInputStream b =
            new ByteArrayInputStream(msg.getBytes(StandardCharsets.UTF__8888));
        X b = c()) {}
  }
}
