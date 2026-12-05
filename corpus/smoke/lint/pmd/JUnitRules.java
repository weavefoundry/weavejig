package pmd;

import java.util.List;

import junit.framework.TestCase;
import org.junit.Before;
import org.junit.jupiter.api.Assertions;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.Test;

/** Probes for the rules about unit tests. */
class JUnitRules {

    /** A JUnit 3 test: its tests have no annotation. */
    public static class ParserTest extends TestCase {
        public static junit.framework.Test suite() {
            return null;
        }

        public void testParse() {
            assertEquals(1, 1);
            assertEquals(2, 2);
        }

        public void testNothing() {
            List.of(1);
        }

        public void helper() {
        }

        private void testPrivately() {
        }
    }

    /** A JUnit Jupiter test class. */
    public static class LexerTest {
        @Test
        public void lexes() {
            Assertions.assertTrue(true);
        }

        @Test
        void lexesTwice() {
            Assertions.assertEquals(1, 1);
            Assertions.assertEquals(2, 2);
            Runnable check = () -> Assertions.assertEquals(3, 3);
            check.run();
        }

        @Test
        void throwsWithoutSaying() {
            try {
                List.of().get(0);
                Assertions.fail();
            } catch (IndexOutOfBoundsException e) {
            }
        }

        @Test
        private void hidden() {
            Assertions.assertFalse(false, "never");
        }

        @Test
        protected void assertsInLambda() {
            Runnable check = () -> Assertions.assertNotNull("x");
            check.run();
        }

        void detached() {
        }

        public void testLooksLikeOne() {
        }

        @Nested
        class Inner {
        }
    }

    /** A JUnit 4 test, in a codebase taken to use JUnit Jupiter. */
    static class OldTest {
        @Before
        public void setUp() {
        }

        @org.junit.Test
        public void old() {
            Assertions.assertEquals(1, 1);
        }
    }

    /** Named like a test, without tests. */
    static class ScannerTests {
        void scan() {
        }
    }

    /** Has tests from a superclass in this file. */
    static class LexerSubTest extends LexerTest {
    }

    private static class PrivateTest {
        @Test
        void runs() {
            Assertions.assertEquals(1, 1);
        }
    }
}
