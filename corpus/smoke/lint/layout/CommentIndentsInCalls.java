class CommentIndentsInCalls {
    void m() {
        foo(
            "a",
                // one
                    // two
                // three
            "b"
        );
        foo(
            "a", // t
                // one
            "b"
        );
        foo(
            "a", // t
                // one
                // one b
            "b"
        );
        foo(
            "a", // t
                    // two
                // three
            "b"
        );
        foo(
            "a", /* t */
                // one
            "b"
        );
        x = 1; // t
            // one
        y = 2;
        x = 1; // t
            // one
            // two
        y = 2;
        x = 1; // t
            // one
                // two
            // three
        y = 2;
    }
}
