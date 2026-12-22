class CommentIndentsInArrays {
    int[][] a = {
        {1, 2
            /* in */
        },
        {1, 2
        /* in */
        },
        {1, 2
                /* in */
        },
        {3}
            // after
    };

    void m() {
        foo(
            "a", // t
                // one
                    // two
                // three
            "b"
        );
        foo(
            "a",
            "b"
            // last
        );
        foo(
            "a",
            "b"
                // last deeper
        );
        foo(
            "a",
            "b"
        // last level with paren
        );
        foo(
            "a",
            "b"
    // last shallower
        );
        foo(
            "a",
                // between deeper
            "b"
        );
        foo(
            "a",
        // between shallower
            "b"
        );
        int x = 1
            + 2;
        // after wrapped
        int y = 1
            + 2;
            // after wrapped deeper
        y++;
    }

    int n() {
        return a.b()
                .c()
                .d(); // t
        // end
    }

    int n2() {
        return a.b()
                .c()
                .d();
                // end deeper
    }

    int n3() {
        return a.b()
                .c();
            // end middle
    }

    String s = "a" +
            "b";
    // end of class
}
