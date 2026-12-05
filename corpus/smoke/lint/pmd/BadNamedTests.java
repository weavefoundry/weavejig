package lint.pmd;

// A test class by its methods, with a name no test class should have.
class BadNamedTests_ {
  @org.junit.jupiter.api.Test
  void works() {}
}

class NestedHolder {
  @org.junit.jupiter.api.Nested
  class Inner {
    @org.junit.jupiter.api.Test
    void works() {}
  }
}

class StaticHolder {
  static class Inner {
    @org.junit.Test
    public void works() {}
  }
}

class Junit3Style extends junit.framework.TestCase {
  public void testIt() {}
}

class ParameterizedOnly {
  @org.junit.jupiter.params.ParameterizedTest
  void works(int i) {}
}

class RepeatedOnly {
  @org.junit.jupiter.api.RepeatedTest(2)
  void works() {}
}

class FactoryOnly {
  @org.junit.jupiter.api.TestFactory
  Object works() {
    return null;
  }
}

class TemplateOnly {
  @org.junit.jupiter.api.TestTemplate
  void works() {}
}

class TestNgStyle {
  @org.testng.annotations.Test
  public void works() {}
}

class BeforeOnly {
  @org.junit.jupiter.api.BeforeEach
  void setUp() {}
}

class TestGood {
  @org.junit.Test
  public void works() {}
}

class GoodIT {
  @org.junit.Test
  public void works() {}
}
