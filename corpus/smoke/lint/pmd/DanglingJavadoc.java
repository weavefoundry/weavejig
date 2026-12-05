/** License header. */
package pmd;

/** Before import. */
import java.util.List;

/** Class doc. */
/** Second class doc. */
public class DanglingJavadoc {
    /** Field doc. */
    int a;

    /** Dangling between annotation and method. */

    @Deprecated
    /** After annotation. */
    void m() {
        /** In a body. */
        int x = 1;
        /** Before a local class. */
        class Local {}
    }

    /** Before a comment. */
    // a line comment
    int b;

    /** Before a block comment. */
    /* block */
    int c;

    /** Before a constructor. */
    DanglingJavadoc() {}

    /** Before an initializer. */
    static {}

    /** Before an enum. */
    enum E {
        /** Constant. */
        A,
        /** Constant B. */
        B;
        /** After constants. */
    }

    /** Record. */
    record R(int x) {}

    @interface Ann {
        /** Element. */
        int value();
    }

    /** At the end. */
}
/** After the class. */
