package pmd;

/** Probes for the rule ImmutableField. */
class ImmutableField1 {
  private int f;
}

class ImmutableField2 {
  private int f = 1;
}

class ImmutableField3 {
  private int f = 1;

  int a() {
    return f;
  }
}

class ImmutableField4 {
  private int f;

  int a() {
    return f;
  }
}

class ImmutableField5 {
  private int f;

  ImmutableField5() {
    f = 1;
  }
}

class ImmutableField6 {
  private int f;

  ImmutableField6() {
    f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField7 {
  private int f;

  ImmutableField7() {
    this.f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField8 {
  private int f;

  ImmutableField8() {
    f = 1;
    f = 2;
  }

  int a() {
    return f;
  }
}

class ImmutableField9 {
  private int f = 1;

  ImmutableField9() {
    f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField10 {
  private int f;

  ImmutableField10() {
    if (b) f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField11 {
  private int f;

  ImmutableField11() {
    if (b) f = 1;
    else f = 2;
  }

  int a() {
    return f;
  }
}

class ImmutableField13 {
  private int f;

  ImmutableField13() {
    if (b) throw e;
    f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField14 {
  private int f;

  ImmutableField14() {
    f = 1;
  }

  ImmutableField14(int a) {}

  int a() {
    return f;
  }
}

class ImmutableField15 {
  private int f;

  ImmutableField15() {
    f = 1;
  }

  ImmutableField15(int a) {
    f = 2;
  }

  int a() {
    return f;
  }
}

class ImmutableField16 {
  private int f;

  ImmutableField16() {
    f = 1;
  }

  ImmutableField16(int a) {
    this();
  }

  int a() {
    return f;
  }
}

class ImmutableField18 {
  private int f;

  ImmutableField18() {
    f = 1;
  }

  ImmutableField18(int a) {
    super();
  }

  int a() {
    return f;
  }
}

class ImmutableField20 {
  private int f;

  {
    f = 1;
  }

  ImmutableField20() {
    f = 2;
  }

  int a() {
    return f;
  }
}

class ImmutableField21 {
  private int f;

  {
    f = 1;
  }

  {
    f = 2;
  }

  int a() {
    return f;
  }
}

class ImmutableField22 {
  private int f;

  ImmutableField22() {
    f = 1;
  }

  void a() {
    f = 2;
  }
}

class ImmutableField23 {
  private int f;

  ImmutableField23() {
    f = 1;
  }

  void a() {
    f++;
  }
}

class ImmutableField24 {
  private int f;

  ImmutableField24() {
    f = 1;
  }

  void a() {
    this.f = 2;
  }
}

class ImmutableField25 {
  private int f;

  ImmutableField25() {
    f = 1;
  }

  void a(ImmutableField25 c) {
    c.f = 2;
  }
}

class ImmutableField26 {
  private int f;

  ImmutableField26() {
    f = 1;
  }

  static class D {
    void a(ImmutableField26 c) {
      c.f = 2;
    }
  }
}

class ImmutableField27 {
  private int f;

  ImmutableField27() {
    f = 1;
  }

  class D {
    void a() {
      f = 2;
    }
  }
}

class ImmutableField28 {
  private int f;

  ImmutableField28() {
    f = 1;
  }

  class D {
    int f;

    void a() {
      f = 2;
    }
  }
}

class ImmutableField30 {
  private int f;

  ImmutableField30() {
    Runnable r =
        () -> {
          f = 1;
        };
  }
}

class ImmutableField31 {
  private int f;

  ImmutableField31() {
    f = 1;
    Runnable r =
        () -> {
          f = 1;
        };
  }
}

class ImmutableField32 {
  private int f;

  ImmutableField32() {
    f = 1;
    Runnable r = () -> o.x(f);
  }
}

class ImmutableField33 {
  private int f;

  ImmutableField33() {
    Runnable r = () -> o.x(f);
    f = 1;
  }
}

class ImmutableField34 {
  private int f;

  ImmutableField34() {
    o.x(f);
    f = 1;
  }
}

class ImmutableField35 {
  private int f;

  ImmutableField35() {
    f = 1;
    o.x(f);
  }
}

class ImmutableField36 {
  private int f;

  ImmutableField36() {
    f = 1;
    f++;
  }
}

class ImmutableField39 {
  private int f;

  ImmutableField39() {
    while (b) {
      f = 1;
    }
  }
}

class ImmutableField40 {
  private int f;

  ImmutableField40() {
    for (; ; ) {
      f = 1;
      break;
    }
  }
}

class ImmutableField41 {
  private int f;

  ImmutableField41() {
    try {
      f = o.x();
    } catch (E e) {
      f = 2;
    }
  }
}

class ImmutableField42 {
  private int f;

  ImmutableField42() {
    try {
      f = o.x();
    } catch (E e) {
      throw e;
    }
  }
}

class ImmutableField43 {
  private int f;

  ImmutableField43() {
    try {
      f = o.x();
    } catch (E e) {
    }
  }
}

class ImmutableField44 {
  private int f;

  ImmutableField44() {
    try {
      f = o.x();
    } finally {
      o.x();
    }
  }
}

class ImmutableField45 {
  private int f;

  ImmutableField45() {
    try {
      o.x();
    } finally {
      f = 1;
    }
  }
}

class ImmutableField46 {
  private int f;

  ImmutableField46() {
    switch (b) {
      case 1:
        f = 1;
        break;
      default:
        f = 2;
    }
  }
}

class ImmutableField47 {
  private int f;

  ImmutableField47() {
    switch (b) {
      case 1:
        f = 1;
        break;
      case 2:
        f = 2;
    }
  }
}

class ImmutableField48 {
  private int f;

  ImmutableField48() {
    switch (b) {
      case 1 -> f = 1;
      default -> f = 2;
    }
  }
}

class ImmutableField49 {
  private int f;

  ImmutableField49() {
    switch (b) {
      case 1 -> f = 1;
      default -> throw e;
    }
  }
}

class ImmutableField50 {
  private int f;

  ImmutableField50() {
    switch (b) {
      case 1:
        f = 1;
      default:
        f = 2;
    }
  }
}

class ImmutableField51 {
  private static int f;
}

class ImmutableField52 {
  private static int f = 1;
}

class ImmutableField53 {
  private static int f = 1;

  int a() {
    return f;
  }
}

class ImmutableField54 {
  private static int f;

  static {
    f = 1;
  }
}

class ImmutableField55 {
  private static int f;

  static {
    f = 1;
  }

  int a() {
    return f;
  }
}

class ImmutableField56 {
  private static int f = 1;

  static {
    f = 1;
  }
}

class ImmutableField57 {
  private static int f;

  static {
    if (b) f = 1;
    else f = 2;
  }
}

class ImmutableField58 {
  private static int f;

  static {
    try {
      f = o.x();
    } catch (E e) {
      f = 2;
    }
  }
}

class ImmutableField59 {
  private static int f;

  static {
    f = 1;
  }

  ImmutableField59() {
    f = 2;
  }
}

class ImmutableField60 {
  private static int f;

  ImmutableField60() {
    f = 2;
  }
}

class ImmutableField61 {
  private static int f;

  static {
    ImmutableField61.f = 1;
  }
}

class ImmutableField62 {
  private volatile int f;

  ImmutableField62() {
    f = 1;
  }
}

class ImmutableField63 {
  private volatile int f = 1;
}

class ImmutableField64 {
  private transient int f;

  ImmutableField64() {
    f = 1;
  }
}

class ImmutableField65 {
  private final int f;

  ImmutableField65() {
    f = 1;
  }
}

class ImmutableField66 {
  private final int f = 1;
}

class ImmutableField67 {
  int f;

  ImmutableField67() {
    f = 1;
  }
}

class ImmutableField68 {
  int f = 1;
}

class ImmutableField69 {
  @Foo private int f = 1;
}

class ImmutableField70 {
  @Foo private int f;

  ImmutableField70() {
    f = 1;
  }
}

class ImmutableField71 {
  @Inject private Foo f = new Foo();
}

class ImmutableField72 {
  @Deprecated private int f = 1;
}

class ImmutableField73 {
  @SuppressWarnings("unused")
  private int f = 1;
}

class ImmutableField74 {
  @SuppressWarnings("a")
  private int f = 1;
}

class ImmutableField75 {
  @Mock private int f;

  ImmutableField75() {
    f = 1;
  }
}

class ImmutableField76 {
  @Value("a")
  private int f;

  ImmutableField76(int a) {
    f = a;
  }
}

class ImmutableField77 {
  private int f = 1, g = 2;

  void a() {
    g = 3;
  }
}

class ImmutableField78 {
  private int f = 1, g;

  ImmutableField78() {
    g = 3;
  }
}

class ImmutableField79 {
  private int f;

  ImmutableField79() {
    assert (f = 1) > 0;
  }
}

class ImmutableField80 {
  private int f;

  ImmutableField80() {
    if (b && (f = 1) > 0) {}
  }
}

class ImmutableField82 {
  private int f;

  ImmutableField82() {
    int g = f = 1;
  }
}

class ImmutableField83 {
  private int f;

  ImmutableField83() {
    o.x(f = 1);
  }
}

class ImmutableField84 {
  private int f;

  ImmutableField84() {
    f = f;
  }
}

class ImmutableField85 {
  private int f;

  ImmutableField85() {
    new Object() {
      void a() {
        f = 1;
      }
    };
  }
}

class ImmutableField86 {
  private int f;

  ImmutableField86() {
    new Object() {
      int a = f;
    };
    f = 1;
  }
}

class ImmutableField88 {
  private int f;
  int g = 1;

  ImmutableField88() {
    a();
    f = 1;
  }

  void a() {
    o.x(f);
  }
}

class ImmutableField89 {
  private int f;

  ImmutableField89() {
    a();
    f = 1;
  }

  void a() {}
}

class ImmutableField90 {
  private int f;

  ImmutableField90() {
    f = 1;
    if (b) {
      f = 2;
    }
  }
}

class ImmutableField91 {
  private int f;

  ImmutableField91() {
    if (b) {
      f = 2;
      return;
    }
    f = 1;
  }
}

class ImmutableField92 {
  private int f;

  ImmutableField92() {
    if (b) {
      f = 2;
      o.x();
    } else {
      throw e;
    }
  }
}

class ImmutableField93 {
  private int f;

  ImmutableField93() {
    do {
      f = 1;
    } while (b);
  }
}

class ImmutableField94 {
  private int f;

  ImmutableField94() {
    synchronized (this) {
      f = 1;
    }
  }
}

class ImmutableField95 {
  private int f;

  ImmutableField95() {
    l:
    {
      f = 1;
    }
  }
}

class ImmutableField96 {
  private int f;

  ImmutableField96() {
    l:
    {
      if (b) break l;
      f = 1;
    }
  }
}

class ImmutableField97 {
  private int[] f = {1};

  void a() {
    f[0] = 3;
  }
}

class ImmutableField98 {
  private int[] f;

  ImmutableField98() {
    f[0] = 3;
  }
}

class ImmutableField99 {
  private int[] f;

  ImmutableField99() {
    f = new int[2];
    f[0] = 3;
  }
}

class ImmutableField100 {
  private Foo f;

  ImmutableField100() {
    f.g = 1;
  }
}

class ImmutableField101 {
  private Foo f;

  ImmutableField101() {
    f = new Foo();
    f.g = 1;
  }
}

class ImmutableField102 {
  private int f;

  ImmutableField102() {
    f = 1;
  }

  ImmutableField102(int a) {
    throw e;
  }
}

class ImmutableField103 {
  private int f;

  ImmutableField103() {
    (f) = 1;
  }
}

class ImmutableField104 {
  private int f;

  ImmutableField104() {
    (this).f = 1;
  }
}

class ImmutableField105 {
  private int f;

  ImmutableField105() {
    ImmutableField105.this.f = 1;
  }
}

class ImmutableField106 {
  private int f;

  ImmutableField106(int f) {
    f = 1;
  }
}

class ImmutableField107 {
  private int f;

  ImmutableField107(int f) {
    this.f = f;
  }
}

class ImmutableField108 {
  private int f;

  ImmutableField108(int f) {
    this.f = f;
    f = 2;
  }
}

class ImmutableField109 {
  private int f;

  ImmutableField109() {
    try {
      f = 1;
      o.x();
    } finally {
    }
  }
}

class ImmutableField110 {
  private int f;

  ImmutableField110() {
    try {
      f = 1;
      o.x();
    } catch (E e) {
      throw e;
    }
  }
}

class ImmutableField111 {
  private int f;

  ImmutableField111() {
    try {
      f = 1;
      o.x();
    } catch (E e) {
      return;
    }
  }
}

class ImmutableField112 {
  private int f;

  ImmutableField112() {
    try {
      f = 1;
      o.x();
    } catch (E e) {
    }
  }
}

class ImmutableField113 {
  private int f;

  ImmutableField113() {
    try {
      f = 1;
    } catch (E e) {
    }
  }
}

class ImmutableField114 {
  private int f;

  ImmutableField114() {
    try {
      o.x();
      f = 1;
    } catch (E e) {
      o.y();
    }
  }
}

class ImmutableField115 {
  private int f;

  ImmutableField115() {
    while (true) {
      f = 1;
      break;
    }
  }
}

class ImmutableField116 {
  private int f;

  ImmutableField116() {
    while (true) {
      if (b) {
        f = 1;
        break;
      }
    }
  }
}

class ImmutableField117 {
  private int f;

  ImmutableField117() {
    f = b ? 1 : 2;
  }
}

class ImmutableField118 {
  private int f;

  ImmutableField118() {
    boolean x = b ? (f = 1) > 1 : (f = 2) > 1;
  }
}

class ImmutableField119 {
  private int f;

  ImmutableField119() {
    throw e;
  }
}

class ImmutableField120 {
  private int f;

  ImmutableField120() {}
}

class ImmutableField121 {
  private int f;

  ImmutableField121() {
    init();
  }

  private void init() {
    f = 1;
  }
}

enum ImmutableField201 {
  A(1);
  private int f;

  ImmutableField201(int a) {
    f = a;
  }
}

enum ImmutableField202 {
  A;
  private int f = 1;
}

record ImmutableField203(int q) {
  private static int f = 1;
}

class ImmutableField204 {
  Object o =
      new Object() {
        private int f = 1;
      };
}

@Data
class ImmutableField205 {
  private int f = 1;
}

@lombok.Data
class ImmutableField206 {
  private int f = 1;
}

@Foo
class ImmutableField207 {
  private int f = 1;
}

class ImmutableField208<T> {
  private T f;

  ImmutableField208(T q) {
    f = q;
  }
}

class ImmutableField209 {
  class D {
    private int f = 1;
  }

  void a(D d) {
    d.f = 2;
  }
}

class ImmutableField211 {
  class D {
    private int f = 1;
  }

  void a(D d) {
    d.f++;
  }
}

@Getter
class ImmutableField212 {
  private int f;

  ImmutableField212() {
    f = 1;
  }
}

@Setter
class ImmutableField213 {
  private int f;

  ImmutableField213() {
    f = 1;
  }
}

@Entity
class ImmutableField214 {
  private int f;

  ImmutableField214() {
    f = 1;
  }
}

class ImmutableField215 {
  @Getter private int f;

  ImmutableField215() {
    f = 1;
  }
}

class ImmutableField216 {
  static class D {
    private int f = 1;
  }

  D[] ds;

  void a() {
    ds[0].f = 2;
  }
}

class ImmutableField217 {
  static class D {
    private int f = 1;
  }

  void a() {
    for (var d : ds) d.f = 2;
    new D().f = 3;
  }
}

class ImmutableField218 {
  static class D {
    private int f = 1;
  }

  void a() {
    get(1).f = 2;
  }

  D get(int i) {
    return null;
  }
}
