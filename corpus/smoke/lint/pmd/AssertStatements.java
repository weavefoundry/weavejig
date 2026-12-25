package a;
import org.testng.annotations.*;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.AfterEach;
class AssertStatements extends junit.framework.TestCase {
  protected void setUp() { assert true; }
  protected void tearDown() { assert true; }
  public void tearDown(int a) { assert true; }
  @BeforeMethod void a() { assert true; }
  @BeforeClass void b() { assert true; }
  @BeforeSuite void c() { assert true; }
  @AfterTest void d() { assert true; }
  @BeforeGroups void e() { assert true; }
  @BeforeAll static void f() { assert true; }
  @AfterEach void g() { assert true; }
  @org.junit.jupiter.api.AfterAll void h() { assert true; }
  @org.junit.jupiter.api.TestTemplate void i() { assert true; }
  @DataProvider Object[][] j() { assert true; }
  @org.testng.annotations.Test private void k() { assert true; }
  @org.junit.Test private static int l() { assert true; }
  public static void testX() { assert true; }
  @org.testng.annotations.AfterMethod void m() { assert true; }
  @org.testng.annotations.BeforeClass void n() { assert true; }
  @org.junit.Rule Object o() { assert true; }
}
class AsrTest2 { protected void setUp() { assert true; } public void setUp() { assert true; } }
abstract class AsrTest3 extends junit.framework.TestCase { protected void setUp() { assert true; } public void testX() { assert true; } }
@org.testng.annotations.Test class AsrTest4 { public void x() { assert true; } }
class AsrTest5 extends SomeTestCase { public void testX() { assert true; } protected void setUp() { assert true; } }
