import org.testng.annotations.Test;
import org.testng.annotations.BeforeMethod;
import org.testng.annotations.AfterMethod;
import org.testng.annotations.BeforeClass;
import org.testng.annotations.AfterClass;
import org.testng.annotations.BeforeTest;
import org.testng.annotations.AfterTest;
import org.testng.annotations.BeforeSuite;
import org.testng.annotations.AfterGroups;
class SetUpTestNg { public void setUp() { } public void tearDown() { } @Test public void a() { } }
class L1 { @BeforeMethod public void setUp() { } @AfterMethod public void tearDown() { } @Test public void a() { } }
class L2 { @BeforeClass public void setUp() { } @AfterClass public void tearDown() { } @Test public void a() { } }
class L3 { @BeforeTest public void setUp() { } @AfterTest public void tearDown() { } @Test public void a() { } }
class L4 { @BeforeSuite public void setUp() { } @AfterGroups public void tearDown() { } @Test public void a() { } }
@Test class L5 { public void setUp() { } }
