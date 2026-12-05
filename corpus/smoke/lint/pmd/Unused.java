package pmd;

import java.io.IOException;
import java.io.InputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.util.List;
import java.util.function.Function;

/** Probes for the rules about what is declared and never used. */
public class Unused {

  private int usedField = 1;
  private int unusedField = 2;
  private static int UNUSED_STATIC = 3;
  private int onlyWritten;
  private int onlyIncremented;
  private int thisRead;
  private int compound;
  private static final long serialVersionUID = 1L;
  @Deprecated private int annotated;
  int packageField;
  public int publicField;
  private int shadowed;
  private int usedInInner;
  private int usedViaOther;
  private int unusedArray[];
  private int first, second;

  public int fields(Unused other) {
    onlyWritten = 5;
    onlyIncremented++;
    this.compound += 2;
    int shadowed = 4;
    Runnable r = () -> System.out.println(usedInInner);
    r.run();
    return usedField + this.thisRead + shadowed + other.usedViaOther + first;
  }

  public void locals(List<String> list, InputStream stream) throws IOException {
    int unused = 5;
    int unusedPrefixIsFine = 0;
    int ignoredToo = 0;
    int plain;
    int assigned;
    assigned = 3;
    int incremented = 0;
    incremented++;
    int compounded = 0;
    compounded += 2;
    int read = 1;
    System.out.println(read);
    int a = 1, b = 2;
    System.out.println(b);
    for (int i = 0; i < 3; i++) {
      System.out.println("x");
    }
    for (int j = 0, k = 0; j < 3; j++) {
      System.out.println("x");
    }
    for (String each : list) {
      System.out.println("x");
    }
    for (String eachUsed : list) {
      System.out.println(eachUsed);
    }
    try (InputStream in = stream) {
      System.out.println("x");
    }
    try (InputStream in2 = stream) {
      in2.read();
    }
    try {
      stream.read();
    } catch (IOException e) {
      System.out.println("x");
    }
    Object o = list;
    if (o instanceof String s) {
      System.out.println("x");
    }
    if (o instanceof Integer n) {
      System.out.println(n);
    }
    Function<String, String> f = x -> "a";
    Function<String, String> g = (String y) -> "a";
    System.out.println(f.apply("") + g.apply(""));
    int usedInLambda = 1;
    Runnable r = () -> System.out.println(usedInLambda);
    r.run();
    int usedInAnonymous = 1;
    new Thread() {
      @Override
      public void run() {
        System.out.println(usedInAnonymous);
      }
    }.start();
    int[] array = new int[2];
    array[0] = 1;
    int[] arrayRead = new int[2];
    System.out.println(arrayRead[0]);
    String str = "a";
    str.length();
    int selfAssigned = 0;
    selfAssigned = selfAssigned + 1;
    var inferred = 1;
    final int constant = 2;
    int chained;
    int other = chained = 3;
    System.out.println(other);
    switch (list.size()) {
      case 0:
        int inSwitch = 1;
        break;
      default:
        break;
    }
    class Local {}
    int _underscore = 1;
  }

  private void unusedMethod() {}

  private void usedMethod() {}

  private static void unusedStatic(int a) {}

  private void overloaded(int a) {}

  private void overloaded(String a) {}

  private void recursive() {
    recursive();
  }

  private void referenced() {}

  private void viaThis() {}

  private void viaOther() {}

  @Deprecated
  private void deprecatedMethod() {}

  @SuppressWarnings("x")
  private void annotatedMethod() {}

  private void readObject(ObjectInputStream in) throws IOException {}

  private void writeObject(ObjectOutputStream out) throws IOException {}

  private Object readResolve() {
    return this;
  }

  private Object writeReplace() {
    return this;
  }

  private void readObjectNoData() {}

  private Unused(int unusedCtorParam) {}

  public Unused() {
    this(1);
  }

  public void callers(Unused other) {
    usedMethod();
    overloaded(1);
    Runnable r = this::referenced;
    r.run();
    this.viaThis();
    other.viaOther();
    params(1, 2, 3, 4);
    native1(1);
  }

  private void params(int used, int unusedParam, int unusedButNamedSo, int ignoredParam) {
    System.out.println(used);
  }

  private native void native1(int nativeParam);

  public void publicParams(int notChecked) {}

  private void onlyAssigned(int assignedParam) {
    assignedParam = 3;
  }

  private void incrementedParam(int inc) {
    inc++;
  }

  static class Nested {
    private int nestedUnused;
    private int usedByOuter;

    private void nestedUnusedMethod() {}

    private void usedByOuterMethod() {}
  }

  int outerUses(Nested n) {
    n.usedByOuterMethod();
    onlyAssigned(1);
    incrementedParam(1);
    return n.usedByOuter;
  }

  enum E {
    A(1);

    private final int code;
    private int unusedInEnum;

    private E(int code) {
      this.code = code;
    }

    private void unusedEnumMethod() {}
  }

  interface I {
    private void unusedInterfaceMethod() {}
  }
}
