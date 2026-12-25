import org.junit.Test;
import org.junit.Before;
import org.junit.After;
import org.junit.BeforeClass;
import org.junit.AfterClass;
public class SetUpJUnit4 {
  public void setUp() { }
  public void tearDown() { }
  @Test public void a() { }
}
class J1 { @Before public void setUp() { } @After public void tearDown() { } @Test public void a() { } }
class J2 { @BeforeClass public void setUp() { } @AfterClass public void tearDown() { } @Test public void a() { } }
class J3 { @Override public void setUp() { } @Override public void tearDown() { } @Test public void a() { } }
class J4 { void setUp() { } void tearDown() { } @Test public void a() { } }
class J5 { private void setUp() { } private void tearDown() { } @Test public void a() { } }
class J6 { static void setUp() { } static void tearDown() { } @Test public void a() { } }
class J7 { public void setUp(int a) { } public void tearDown(int a) { } @Test public void a() { } }
class J8 { public int setUp() { return 1; } public int tearDown() { return 2; } @Test public void a() { } }
class J9 { public void setUp() { } public void tearDown() { } }
class J10Test { public void setUp() { } public void tearDown() { } }
class J11 extends junit.framework.TestCase { public void setUp() { } public void tearDown() { } @Test public void a() { } }
class J12 extends junit.framework.TestCase { public void setUp() { } public void tearDown() { } public void testA() { } }
class J13 { @Before @Deprecated public void setUp() { } @Deprecated public void tearDown() { } @Test public void a() { } }
class J14 { public void setup() { } public void teardown() { } @Test public void a() { } }
abstract class J15 { public abstract void setUp(); public void tearDown() { } @Test public void a() { } }
class J16 { class In { public void setUp() { } @Test public void a() { } } public void setUp() { } }
class J17 extends J1 { public void setUp() { } public void tearDown() { } @Test public void a() { } }
class J18 { @Before public void setUp() { } public void tearDown() { } }
class J19 { public void setUp() { } @org.junit.Test public void a() { } }
class J20 { @Before public void tearDown() { } @After public void setUp() { } @Test public void a() { } }
class J21 { public void setUp() { } @Test void a() { } }
class J22 { void f() { new Object() { public void setUp() { } @Test public void q() { } }; } }
