class CommentIndentRuns {
    void m() {
        x = 1;
            // a16
                // b20
                    // c24
            // d16
        y = 2;
        x = 1;
            // a16
                // b20
            // c16
                // d20
        y = 2;
        x = 1;
            // a12

            // b12
        y = 2;
        x = 1;
            // a12
        // b8
            // c12
        y = 2;
        foo(
            a(
                1),
            "b"
            // level with b
        );
        foo(
            a(
                1)
                // level with 1
        );
        foo(
            a(
                1)
            // level with a
        );
        foo(a,
            b
            /* block last */
        );
        foo(a,
            b
                /* block last deeper */
        );
        int[] v = {
            1,
            2
                // deeper before array end
        };
        if (a) {
            x = a
                + b; // t
            // after t in block
        }
        if (a) {
            x = a
                + b; // t
                // after t in block deeper
        }
    }

    abstract void f(
        int a);
    // after abstract
}
