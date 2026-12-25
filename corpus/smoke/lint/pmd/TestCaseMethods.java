import junit.framework.TestCase;
import junit.framework.Test;
import junit.framework.TestSuite;
public class TestCaseMethods extends TestCase {
  public void setup() { }
  public void TearDown() { }
  public void SETUP() { }
  public void teardown() { }
  public void setUp() { }
  protected void setup(int a) { }
  private void Setup() { }
  static void setUP() { }
  int tearDOWN() { return 1; }
  public void suite() { }
  public static Test suite(int a) { return null; }
}
class S1 extends TestCase { public static Test suite() { return null; } }
class S2 extends TestCase { private static Test suite() { return null; } }
class S3 extends TestCase { static Test suite() { return null; } }
class S4 extends TestCase { public void suite() { } }
class S5 extends TestCase { public Test suite() { return null; } }
class S6 { public Test suite() { return null; } public void setup() { } public void tearDown() { } }
class S7 extends TestCase { public Test Suite() { return null; } }
class S8 extends TestCaseMethods { public void setup() { } public Test suite() { return null; } }
abstract class S9 extends TestCase { public void setup() { } abstract Test suite(); }
class S10 extends TestSuite { public void setup() { } public Test suite() { return null; } }
class S11 { static class In extends TestCase { public void setup() { } } }
class STest extends Unknown { public void setup() { } public Test suite() { return null; } public void setUp() { } public void tearDown() { } }
class S12 extends TestCase { public final static Test suite() { return null; } private void suite(int b) { } void suite(String c) { } }
