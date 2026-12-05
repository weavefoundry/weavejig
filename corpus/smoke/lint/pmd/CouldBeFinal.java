package pmd;

import java.io.IOException;
import java.io.InputStream;
import java.util.List;
import java.util.function.BiFunction;

/** Probes for the rules about variables that are never assigned again. */
public abstract class CouldBeFinal {

  CouldBeFinal(int ctorParam, final int finalCtorParam, int reassignedCtor) {
    reassignedCtor = ctorParam + finalCtorParam;
    System.out.println(reassignedCtor);
  }

  abstract int abstractMethod(int abstractParam);

  native int nativeMethod(int nativeParam);

  int params(int used, int unusedOne, final int alreadyFinal, int reassigned, int incremented, int... rest) {
    reassigned = 3;
    incremented++;
    return used + alreadyFinal + reassigned + incremented + rest.length;
  }

  int compound(int added, int[] elementAssigned, List<String> called) {
    added += 2;
    elementAssigned[0] = 1;
    called.clear();
    return added;
  }

  int inLambda(int captured, int assignedInLambda) {
    Runnable r = () -> System.out.println(captured);
    r.run();
    BiFunction<Integer, Integer, Integer> f = (lambdaA, lambdaB) -> lambdaA + lambdaB;
    BiFunction<Integer, Integer, Integer> g = (Integer typedA, Integer typedB) -> typedA + typedB;
    return f.apply(1, 2) + g.apply(1, 2);
  }

  void locals(List<String> list, InputStream stream) throws IOException {
    int once = 1;
    final int alreadyFinal = 2;
    int twice = 1;
    twice = 2;
    int incremented = 0;
    incremented++;
    int compounded = 0;
    compounded -= 1;
    int declaredThenAssigned;
    declaredThenAssigned = 4;
    int neverAssigned;
    int branches;
    if (list.isEmpty()) {
      branches = 1;
    } else {
      branches = 2;
    }
    int maybe;
    if (list.isEmpty()) {
      maybe = 1;
    }
    int inLoop;
    for (int i = 0; i < 3; i++) {
      inLoop = i;
      System.out.println(inLoop);
    }
    for (int constantIndex = 0; constantIndex < 3; ) {
      break;
    }
    for (String each : list) {
      System.out.println(each);
    }
    for (final String eachFinal : list) {
      System.out.println(eachFinal);
    }
    for (String eachReassigned : list) {
      eachReassigned = "";
      System.out.println(eachReassigned);
    }
    try (InputStream in = stream) {
      in.read();
    } catch (IOException e) {
      throw e;
    }
    Object o = list;
    if (o instanceof String s) {
      System.out.println(s);
    }
    var inferred = 1;
    int a = 1, b = 2;
    b = 3;
    int unusedLocal = 5;
    int[] array = new int[2];
    array[0] = 1;
    int assignedInLambda = 0;
    Runnable r = () -> {
      int lambdaLocal = 1;
      System.out.println(lambdaLocal);
    };
    r.run();
    int nestedAssign = 0;
    int other = nestedAssign = 3;
    switch (list.size()) {
      case 0:
        int inSwitch = 1;
        System.out.println(inSwitch);
        break;
      default:
        break;
    }
    int tryAssigned;
    try {
      tryAssigned = stream.read();
    } catch (IOException e) {
      tryAssigned = 0;
    }
    int whileAssigned;
    do {
      whileAssigned = 1;
    } while (list.isEmpty());
    int switchAssigned;
    switch (list.size()) {
      case 0 -> switchAssigned = 1;
      default -> switchAssigned = 2;
    }
    System.out.println(once + alreadyFinal + twice + incremented + compounded + declaredThenAssigned + branches + inferred + a + b + other + tryAssigned + whileAssigned + switchAssigned);
  }

  interface I {
    void noBody(int interfaceParam);

    default int withBody(int defaultParam) {
      return defaultParam;
    }
  }

  record R(int component) {
    R(int component) {
      this.component = component;
    }

    R(int first, int second) {
      this(first + second);
    }
  }

  enum E {
    A;

    void m(int enumParam) {
      System.out.println(enumParam);
    }
  }

  static void main(String[] args) {
    System.out.println(args.length);
  }
}
