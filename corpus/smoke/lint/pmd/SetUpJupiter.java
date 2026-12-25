import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.RepeatedTest;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.params.ParameterizedTest;
class SetUpJupiter { void setUp() { } void tearDown() { } @Test void a() { } }
class K1 { @BeforeEach void setUp() { } @AfterEach void tearDown() { } @Test void a() { } }
class K2 { @BeforeAll static void setUp() { } @AfterAll static void tearDown() { } @Test void a() { } }
class K3 { void setUp() { } void tearDown() { } @ParameterizedTest void a() { } }
class K4 { private void setUp() { } private void tearDown() { } @Test void a() { } }
class K5 { void setUp() { } void tearDown() { } @Nested class N { @Test void a() { } } }
class K6 { @Nested class N { void setUp() { } @Test void a() { } } }
class K7 { static void setUp() { } void tearDown(TestInfo i) { } @Test void a() { } }
class K8 { @RepeatedTest(2) void a() { } void setUp() { } }
interface K9 { default void setUp() { } @Test default void a() { } }
class K10 { void setUp() { } @TestFactory Object a() { return null; } }
class K11 extends Unknown { public void setUp() { } @Test void a() { } }
class K12 { @Foo void setUp() { } @Test void a() { } }
