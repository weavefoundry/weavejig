class A {
  void f() {
    try (Connection setup = ds.getConnection();
        Statement st = setup.createStatement()) {
      f();
    }
    try (Connection setup = ds.getConnection(); ) {
      f();
    }
    try (setup) {
      f();
    }
    try (setup;
        a) {
      f();
    }
    try (A a = b;
        B b = c) {
      f();
    }
    try (A a = b;
        B b = c; ) {
      f();
    }
    try (MarkTestableInputStream in =
            new MarkTestableInputStream(new NullInputStream(leeeeeeeeeeeeeen, false, false));
        MarkShieldInputStream msis = new MarkShieldInputStream(in)) {
      f();
    }
    try (MarkTestableInputStream in =
        new MarkTestableInputStream(new NullInputStream(leeeeeeeeeeeeeen, false, false))) {
      f();
    }
    try (MarkTestableInputStream in =
        new MarkTestableInputStream(new NullInputStream(leeeeeeeeeeeeeen, false, false)); ) {
      f();
    }
    try (@SuppressWarnings("unused")
            Connection con = reporting.getConnection();
        Connection other = statsOnly.getConnection()) {
      f();
    }
    try (@SuppressWarnings("unused")
        Connection con = reporting.getConnection()) {
      f();
    }
    try (@A Connection con = reporting.getConnection()) {
      f();
    }
    try (@A Connection con = reporting.getConnection();
        @A B x = y) {
      f();
    }
    try (@A @B Connection con = reporting.getConnection()) {
      f();
    }
    try (final Connection con = reporting.getConnection();
        final B x = y) {
      f();
    }
    try ( // foo
    A a = b;
        B b = c) {
      f();
    }
    try (A a = b; // foo
        B b = c) {
      f();
    }
    try (A a = b;
        B b = c // baz
        ) {
      f();
    }
    try (A a = b // foo
    ) {
      f();
    }
    try (OneInputStreamOperatorTestHarness<DataFileRewriteRunner.ExecutedGroup, Trigger>
        testHarness = harness()) {
      f();
    }
    try (OneInputStreamOperatorTestHarness<
            CommittableMessage<IcebergCommittable>, CommittableMessage<IcebergCommittable>>
        testHarness = getTestHarness()) {
      f();
    }
    try (KeyedBroadcastOperatorTestHarness<
            SerializedEqualityValues, IndexCommand, IndexCommand, DVPosition>
        harness = createHarness()) {
      f();
    }
    try (KeyedBroadcastOperatorTestHarness<
                SerializedEqualityValues, IndexCommand, IndexCommand, DVPosition>
            harness = createHarness();
        A a = b) {
      f();
    }
    try (OneInputStreamOperatorTestHarness<DataFileRewriteRunner.ExecutedGroup, Trigger, Foo>
        testHarness = harness()) {
      f();
    }
    try (OneInputStreamOperatorTestHarness<DataFileRewriteRunner> testHarness =
        harnesssssssssssssssssss()) {
      f();
    }
    try (CloseableIterable<FileScanTask> taskIterable =
            MicroBatches.openManifestFile(
                table().io(), table().specs(), caseSensitive, curSnapshot, scanAllFiles);
        CloseableIterator<FileScanTask> taskIter = taskIterable.iterator()) {
      f();
    }
  }
}
