class Fixture {
  class Tag {
    void f() {
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            // First call will trigger compilation (and therefore be slower)
            // For performance tests call each once to warm-up and once to
            // test
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
            // Uncomment for a performance test and compare times of these
            // test runs
            // new ELInterpreterWrapper(true, "TagSetters"),
            // new ELInterpreterWrapper(false, "Default"),
          };
    }
  }

  class Tag {
    void f() {
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"), new ELInterpreterWrapper(false, "Defaul"),
            // Uncomment for a performance test and compare times of these
          };
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            // test
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
          };
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
          };
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default"),
            // Uncomment for a performance test and compare times of these
          };
      ELInterpreter[] elInterpreters =
          new ELInterpreter[] {
            new ELInterpreterWrapper(true, "TagSetters"),
            new ELInterpreterWrapper(false, "Default1"),
            // Uncomment for a performance test and compare times of these
          };
    }
  }

  class Tag {
    Object[] a = {
      // test
      foooooooooooooo, baaaaaaaaaaaaaaaaaar
    };
    Object[] a = {/* test */ foooooooooooooo, baaaaaaaaaaaaaaaaaar};
    Object[] a = {
        /* test */
      foooooooooooooo, baaaaaaaaaaaaaaaaaar
    };
    Object[] a = { // test
      foooooooooooooo, baaaaaaaaaaaaaaaaaar
    };
    Object[] a = {
      // test
      foooooooooooooo,
      // test
      baaaaaaaaaaaaaaaaaar
    };
    Object[] a = {
      // test
      foooooooooooooo, baaaaaaaaaaaaaaaaaar,
    };
    Object[] a = {
      // test
      foooooooooooooo
    };
    Object[] a = {
      // test

      foooooooooooooo, baaaaaaaaaaaaaaaaaar
    };

    @A({
      // test
      foooooooooooooo,
      baaaaaaaaaaaaaaaaaar
    })
    int x;

    @A({
      // test
      foooooooooooooo,
      baaaaaaaaaaaaaaaaaar,
    })
    int x;
  }

  class Par {
    void a(
        @DefaultValue("true")
            @QueryParam("connectorsOnly")
            @Parameter(description = "Whether to list only connectors instead of all plugins")
            boolean connectorsOnly) {}

    void a(
        @DefaultValue("true")
            @QueryParam("connectorsOnly")
            @Parameter(description = "Whether to list")
            boolean connectorsOnly) {}

    void a(
        @DefaultValue
            @QueryParam("connectorsOnly")
            @Parameter(description = "Whether to list only connectors instead of all plugins")
            boolean connectorsOnly) {}

    void a(
        @DefaultValue("true")
            @QueryParam(
                "connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy")
            boolean connectorsOnly) {}

    void a(
        @QueryParam(
                "connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy")
            boolean connectorsOnly) {}

    void a(
        @QueryParam
            boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam @Foo
            boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam("a")
            boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam("a") @Foo
            final boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam("a")
            final @Foo boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @Foo @QueryParam("a")
            boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam("a") @QueryParam("b")
            boolean
                connectorsOnlyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) {}

    void a(
        @QueryParam("a")
            @QueryParam("b")
            @QueryParam(
                c = "Whether to list only connectors instead of all pluginsssssssssssssssssss")
            boolean con,
        int b) {}
  }

  class Par2 {
    void a(
        @QueryParam("a") // c
            @QueryParam("b")
            boolean con,
        int b) {}

    void a(
        @QueryParam("a")
            // c
            @QueryParam("b")
            boolean con,
        int b) {}

    void a(@QueryParam("a") /* c */ @QueryParam("b") boolean con, int b) {}

    void a(
        @QueryParam("a") @QueryParam("b") // c
            boolean con,
        int b) {}

    void a(
        @QueryParam("a") @QueryParam("b") boolean con, // c
        int b) {}

    void a(
        @QueryParam({
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            })
            @QueryParam("b")
            boolean con) {}

    void a(
        @A
            @QueryParam({
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            })
            @QueryParam("b")
            boolean con) {}

    record A(
        @DefaultValue("true")
            @QueryParam("connectorsOnly")
            @Parameter(description = "Whether to list only connectors instead of all plugins")
            boolean connectorsOnly) {}
  }

  class Fld {
    @J2ktIncompatible
    @GwtIncompatible // not used by GWT emulation
    @VisibleForTesting
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible @GwtIncompatible // not used by GWT emulation
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible // not used by GWT emulation
    @VisibleForTesting
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible // not used by GWT emulation
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible
    @GwtIncompatible // not used by GWT emulation
    @VisibleForTesting
    int x;

    @J2ktIncompatible @GwtIncompatible @VisibleForTesting // not used by GWT emulation
    int x;

    @J2ktIncompatible
    // not used by GWT emulation
    @VisibleForTesting
    int x;

    @J2ktIncompatible
    // not used by GWT emulation
    @VisibleForTesting
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible @GwtIncompatible /* not used by GWT emulation */ @VisibleForTesting
    static final String SHARED_SECRETS_CLASSNAME = "sun.misc.SharedSecrets";

    @J2ktIncompatible
    @GwtIncompatible
    @B // not used by GWT emulation
    @VisibleForTesting
    int x;

    @J2ktIncompatible @GwtIncompatible @VisibleForTesting
    static final String SHARED_SECRETS_CLASSNAMEEEEEEEEEEEEEEEEEEEEEEE = "sun.misc.SharedSecrets";
  }
}
