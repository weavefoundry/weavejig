package a;
class AssertionsOfJUnit3 extends junit.framework.TestCase {
  Object a, b; boolean something; int i, j; double d; long l; String s; Boolean B; Integer I; int[] x;
  
  public void testMethod() {
    assert a == b;
    Runnable r = () -> { assert a == b; };
    new Object() { void q() { assert a == b; } };
    assertTrue(a.equals(b));
    assertTrue(!a.equals(b));
    assertTrue(!something);
    assertFalse(!something);
    assertTrue(a == b);
    assertTrue(a != b);
    assertTrue(a == null);
    assertTrue(null != a);
    assertEquals(null, a);
    assertNotEquals(null, a);
    assertEquals(a, null);
    assertEquals("a", "b");
    assertEquals("a", "a");
    assertFalse(a.equals(b));
    assertFalse(!a.equals(b));
    assertFalse(a == b);
    assertFalse(a != b);
    assertFalse(a == null);
    assertFalse(a != null);
    assertTrue("m", a.equals(b));
    assertTrue("m", !something);
    assertTrue("m", a == null);
    assertEquals("m", null, a);
    assertEquals(true, something);
    assertEquals(something, false);
    assertEquals(true, B);
    assertEquals("m", true, something);
    assertTrue(i == j);
    assertTrue(i == 1);
    assertTrue(d == 1.0);
    assertTrue(i != j);
    assertTrue(l == i);
    assertTrue(I == i);
    assertTrue(I == I);
    assertTrue(s == "x");
    assertTrue((a == b));
    assertTrue(!(a == b));
    assertTrue(!(a.equals(b)));
    assertTrue(i > j);
    assertTrue(a instanceof String);
    assertTrue(equals(b));
    assertTrue(a.equals(b, a));
    assertTrue(true);
    assertTrue(false);
    assertFalse(true);
    assertFalse(false);
    assertEquals(1, 2);
    assertEquals(1, 1);
    assertSame(null, a);
    assertNull(null);
    assertNotNull(a != null);
    assertTrue(Objects.equals(a, b));
    assertTrue(Arrays.equals(x, x));
    assertTrue(!!something);
    assertTrue(something == false);
    assertTrue(something == true);
    assertTrue(a == b && something);
    org.junit.Assert.assertTrue(a == b);
    Assert.assertTrue(a == b);
    assertTrue(s.isEmpty());
    assertTrue(x == null);
    assertEquals(something, B);
    assertEquals(null, null);
    assertEquals("m", "a", "b");
    assertNotEquals(true, something);
    assertNotEquals("a", "b");
    assertThat(a.equals(b), is(true));
  }
  void helper() { assert a == b; assertTrue(a == b); }
  @org.junit.Before public void setUp() { assert a == b; assertTrue(a == b); }
}
