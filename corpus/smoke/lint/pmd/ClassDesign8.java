package probe.pmd;

/** Probes for PMD's CommentDefaultAccessModifier. */
public class ClassDesign8 {

  int field;
  /* default */ int commentedField;
  /* package */ int packageField;
  /*default*/ int tightField;
  /* Default */ int capitalField;
  /* package-private */ int otherWordField;
  // default
  int lineCommentField;
  /** default */
  int javadocField;
  /* default */
  int commentOnLineBefore;
  static /* default */ int commentAfterModifier;
  static int /* default */ commentAfterType;
  int commentAfterName /* default */;
  @Deprecated /* default */ int commentAfterAnnotation;
  /* default */ @Deprecated int commentBeforeAnnotation;
  int a, b;
  private int privateField;
  protected int protectedField;
  public int publicField;

  ClassDesign8() {}

  /* default */ ClassDesign8(int x) {}

  void method() {}

  /* default */ void commentedMethod() {}

  static void staticMethod() {}

  abstract static class Nested {
    abstract void abstractMethod();

    int nestedField;
  }

  /* default */ abstract static class CommentedNested {
    /* default */ abstract void commentedAbstractMethod();
  }

  class Inner {}

  interface NestedInterface {
    int CONSTANT = 1;

    void interfaceMethod();

    class InInterface {
      int field;
    }
  }

  enum NestedEnum {
    ONE;

    int enumField;

    NestedEnum() {}

    void enumMethod() {}
  }

  @interface NestedAnnotation {
    int value();
  }

  record NestedRecord(int x) {
    NestedRecord {}

    void recordMethod() {}

    static int recordStatic;
  }

  Object anonymous =
      new Object() {
        int anonymousField;

        void anonymousMethod() {}
      };

  void locals() {
    int local = 1;
    class Local {
      int localClassField;
    }
  }

  static {
    System.out.println();
  }

  @com.google.common.annotations.VisibleForTesting
  void visibleGuava() {}

  @android.support.annotation.VisibleForTesting
  void visibleAndroid() {}

  @androidx.annotation.VisibleForTesting
  void visibleAndroidx() {}

  @co.elastic.clients.util.VisibleForTesting
  void visibleElastic() {}

  @org.assertj.core.util.VisibleForTesting
  void visibleAssertj() {}

  @org.junit.jupiter.api.Test
  void jupiterTest() {}

  @org.junit.jupiter.api.extension.RegisterExtension
  Object registered;

  @org.junit.jupiter.params.ParameterizedTest
  void parameterized() {}

  @org.junit.jupiter.api.RepeatedTest(1)
  void repeated() {}

  @org.junit.jupiter.api.TestFactory
  void factory() {}

  @org.junit.jupiter.api.TestTemplate
  void template() {}

  @org.junit.jupiter.api.BeforeEach
  void beforeEach() {}

  @org.junit.jupiter.api.BeforeAll
  static void beforeAll() {}

  @org.junit.jupiter.api.AfterEach
  void afterEach() {}

  @org.junit.jupiter.api.AfterAll
  static void afterAll() {}

  @org.junit.jupiter.api.Nested
  class NestedTests {}

  @org.junit.jupiter.api.Disabled
  void disabled() {}

  @org.junit.jupiter.api.io.TempDir
  Object tempDir;

  @org.junit.Test
  void junit4Test() {}

  @org.junit.Before
  void junit4Before() {}

  @org.junit.After
  void junit4After() {}

  @org.junit.BeforeClass
  static void junit4BeforeClass() {}

  @org.junit.Rule
  Object junit4Rule;

  @org.testng.annotations.Test
  void testngTest() {}

  @org.testng.annotations.AfterClass
  void testngAfterClass() {}

  @org.testng.annotations.AfterGroups
  void testngAfterGroups() {}

  @org.testng.annotations.AfterMethod
  void testngAfterMethod() {}

  @org.testng.annotations.AfterSuite
  void testngAfterSuite() {}

  @org.testng.annotations.AfterTest
  void testngAfterTest() {}

  @org.testng.annotations.BeforeClass
  void testngBeforeClass() {}

  @org.testng.annotations.BeforeGroups
  void testngBeforeGroups() {}

  @org.testng.annotations.BeforeMethod
  void testngBeforeMethod() {}

  @org.testng.annotations.BeforeSuite
  void testngBeforeSuite() {}

  @org.testng.annotations.BeforeTest
  void testngBeforeTest() {}

  @org.testng.annotations.DataProvider
  void testngDataProvider() {}

  @org.testng.annotations.Factory
  void testngFactory() {}

  @org.mockito.Mock
  Object mock;

  @org.junit.jupiter.api.DynamicTest
  void dynamic() {}

  @org.junit.jupiter.params.provider.MethodSource
  void methodSource() {}
}

class TopLevel {}

/* default */ class CommentedTopLevel {}

enum TopLevelEnum {
  ONE
}

interface TopLevelInterface {}
