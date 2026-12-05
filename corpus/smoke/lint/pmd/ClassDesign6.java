package probe.pmd;

/** Probes for the PMD rules about singletons. */
public class ClassDesign6 {

  private static ClassDesign6 instance;
  private static Object other;
  private Object lazy;
  private static volatile ClassDesign6 safe;

  // --- SingletonClassReturningNewInstance ---

  static class ReturnsNew {
    public static ReturnsNew getInstance() {
      return new ReturnsNew();
    }
  }

  static class ReturnsNewNonStatic {
    ReturnsNewNonStatic getInstance() {
      return new ReturnsNewNonStatic();
    }
  }

  static class ReturnsLocal {
    public static ReturnsLocal getInstance() {
      ReturnsLocal local = new ReturnsLocal();
      return local;
    }
  }

  static class ReturnsLocalAssignedLater {
    public static ReturnsLocalAssignedLater getInstance() {
      ReturnsLocalAssignedLater local;
      local = new ReturnsLocalAssignedLater();
      return local;
    }
  }

  static class ReturnsLocalFromCall {
    public static Object getInstance() {
      Object local = String.valueOf(1);
      return local;
    }
  }

  static class ReturnsField {
    private static final ReturnsField INSTANCE = new ReturnsField();

    public static ReturnsField getInstance() {
      return INSTANCE;
    }
  }

  static class ReturnsLazyField {
    private static ReturnsLazyField field;

    public static ReturnsLazyField getInstance() {
      if (field == null) {
        field = new ReturnsLazyField();
      }
      return field;
    }
  }

  static class ReturnsOtherType {
    public static Object getInstance() {
      return new Object();
    }
  }

  static class ReturnsCall {
    public static Object getInstance() {
      return create();
    }

    static Object create() {
      return null;
    }
  }

  static class SometimesNew {
    private static final SometimesNew EMPTY = new SometimesNew();

    public static SometimesNew getInstance(String key) {
      if (key == null) {
        return EMPTY;
      }
      return new SometimesNew();
    }
  }

  static class NewInTernary {
    private static NewInTernary cached;

    public static NewInTernary getInstance() {
      return cached != null ? cached : new NewInTernary();
    }
  }

  static class OtherName {
    public static OtherName create() {
      return new OtherName();
    }

    public static OtherName getinstance() {
      return new OtherName();
    }
  }

  static class LocalShadowingField {
    private static LocalShadowingField instance;

    public static LocalShadowingField getInstance() {
      LocalShadowingField instance = new LocalShadowingField();
      return instance;
    }
  }

  static class NewInLambda {
    public static Runnable getInstance() {
      Runnable r = () -> new Object();
      return r;
    }
  }

  static class VoidGetInstance {
    public static void getInstance() {
      new Object();
    }
  }

  // --- SingleMethodSingleton ---

  static class Overloaded {
    public static Overloaded getInstance() {
      return null;
    }

    public static Overloaded getInstance(Object o) {
      return null;
    }
  }

  static class OverloadedThree {
    static Object getInstance() {
      return null;
    }

    static Object getInstance(Object o) {
      return null;
    }

    static Object getInstance(Object o, Object p) {
      return null;
    }
  }

  static class OverloadedNonStatic {
    Object getInstance() {
      return null;
    }

    Object getInstance(Object o) {
      return null;
    }
  }

  static class OverloadedMixed {
    static Object getInstance() {
      return null;
    }

    Object getInstance(Object o) {
      return null;
    }
  }

  static class OverloadedPrivate {
    public static Object getInstance() {
      return null;
    }

    private static Object getInstance(Object o) {
      return null;
    }
  }

  interface OverloadedInterface {
    Object getInstance();

    Object getInstance(Object o);
  }

  enum OverloadedEnum {
    ONE;

    static Object getInstance() {
      return null;
    }

    static Object getInstance(Object o) {
      return null;
    }
  }

  static class Single {
    static Object getInstance() {
      return null;
    }
  }

  // --- NonThreadSafeSingleton ---

  public static ClassDesign6 unsafe() {
    if (instance == null) {
      instance = new ClassDesign6();
    }
    return instance;
  }

  public static synchronized ClassDesign6 locked() {
    if (instance == null) {
      instance = new ClassDesign6();
    }
    return instance;
  }

  public static ClassDesign6 lockedBlock() {
    synchronized (ClassDesign6.class) {
      if (instance == null) {
        instance = new ClassDesign6();
      }
    }
    return instance;
  }

  public static ClassDesign6 doubleChecked() {
    if (safe == null) {
      synchronized (ClassDesign6.class) {
        if (safe == null) {
          safe = new ClassDesign6();
        }
      }
    }
    return safe;
  }

  public ClassDesign6 nonStaticMethod() {
    if (instance == null) {
      instance = new ClassDesign6();
    }
    return instance;
  }

  public Object nonStaticField() {
    if (lazy == null) {
      lazy = new Object();
    }
    return lazy;
  }

  public static Object reversed() {
    if (null == other) {
      other = new Object();
    }
    return other;
  }

  public static Object notNull() {
    if (other != null) {
      return other;
    }
    other = new Object();
    return other;
  }

  public static Object assignedFromCall() {
    if (other == null) {
      other = String.valueOf(1);
    }
    return other;
  }

  public static Object otherFieldAssigned() {
    if (other == null) {
      instance = new ClassDesign6();
    }
    return other;
  }

  public static Object withElse() {
    if (other == null) {
      other = new Object();
    } else {
      other.hashCode();
    }
    return other;
  }

  public static Object noBraces() {
    if (other == null) other = new Object();
    return other;
  }

  public static Object combined() {
    if (other == null && instance == null) {
      other = new Object();
    }
    return other;
  }

  public static Object viaThisClass() {
    if (ClassDesign6.other == null) {
      ClassDesign6.other = new Object();
    }
    return other;
  }

  public static void localVariable() {
    Object local = null;
    if (local == null) {
      local = new Object();
    }
  }

  static {
    if (other == null) {
      other = new Object();
    }
  }
}
