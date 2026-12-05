package pmd;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;

/** Probes for the rules about loops, switches and the shape of statements. */
class Loops {
  int[] field = new int[3];
  List<String> names = new ArrayList<>();

  // ForLoopVariableCount
  void variableCount(int[] a) {
    for (int i = 0, j = 0; i < 10; i++, j += 2) {
      a[i] = j;
    }
    for (int i = 0, j = 0, k = 1; i < 10; i++) {
      a[i] = j + k;
    }
    for (int i = 0; i < 10; i++) {
      a[i] = 0;
    }
    int x;
    int y;
    for (x = 0, y = 0; x < 3; x++, y++) {
      a[x] = y;
    }
    for (; ; ) {
      break;
    }
    for (int i = 0, n = a.length; i < n; i++) {
      a[i]++;
    }
  }

  // ForLoopCanBeForeach
  void foreach(List<String> l, int[] a, String[] strings) {
    for (int i = 0; i < l.size(); i++) {
      System.out.println(l.get(i));
    }
    for (int i = 0; i < a.length; i++) {
      System.out.println(a[i]);
    }
    for (int i = 0; i < a.length; ++i) {
      System.out.println(a[i]);
    }
    for (int i = 0; i < a.length; i += 1) {
      System.out.println(a[i]);
    }
    for (int i = 0; a.length > i; i++) {
      System.out.println(a[i]);
    }
    for (int i = 0; i <= a.length - 1; i++) {
      System.out.println(a[i]);
    }
    for (int i = 0; i != a.length; i++) {
      System.out.println(a[i]);
    }
    for (int i = 1; i < a.length; i++) {
      System.out.println(a[i]);
    }
    for (int i = 0; i < a.length; i++) {
      System.out.println(a[i] + i);
    }
    for (int i = 0; i < a.length; i++) {
      a[i] = 1;
    }
    for (int i = 0; i < a.length; i++) {
      a[i]++;
    }
    for (int i = 0; i < l.size(); i++) {
      l.set(i, "x");
    }
    for (int i = 0; i < l.size(); i++) {
      System.out.println(strings[i]);
    }
    for (int i = 0; i < a.length; i += 2) {
      System.out.println(a[i]);
    }
    for (int i = 0; i < this.field.length; i++) {
      System.out.println(this.field[i]);
    }
    for (int i = 0; i < field.length; i++) {
      System.out.println(field[i]);
    }
    for (int i = 0; i < names.size(); i++) {
      System.out.println(names.get(i));
    }
    for (int i = 0; i < this.names.size(); i++) {
      System.out.println(this.names.get(i));
    }
    for (int i = 0; i < a.length; i++) {
      System.out.println("no use");
    }
    for (Iterator<String> it = l.iterator(); it.hasNext(); ) {
      String s = it.next();
      System.out.println(s);
    }
    for (Iterator<String> it = l.iterator(); it.hasNext(); ) {
      String s = it.next();
      it.remove();
    }
    for (Iterator<String> it = l.iterator(); it.hasNext(); ) {
      System.out.println(it.next());
    }
    for (int i = 0; i < l.size(); i++) {
      l.get(i).trim();
      l.remove(i);
    }
    int j;
    for (j = 0; j < a.length; j++) {
      System.out.println(a[j]);
    }
    for (int i = 0; i < l.size(); i++) {
      String s = l.get(i);
      String t = l.get(i);
    }
    for (int i = 0; i < getList().size(); i++) {
      System.out.println(getList().get(i));
    }
    for (int i = 0; i < strings[0].length(); i++) {
      System.out.println(strings[0].charAt(i));
    }
    for (int i = 0; i < l.size(); i++) System.out.println(l.get(i));
    for (int i = 0; i < l.size(); i++) {
      i = i + 0;
      System.out.println(l.get(i));
    }
    for (int i = 0; i < a.length; i++) {
      System.out.println(a[i]);
      System.out.println(a.length);
    }
    for (int i = 0; i < a.length; i++) {
      System.out.println(strings[a[i]]);
    }
  }

  List<String> getList() {
    return names;
  }

  // AvoidBranchingStatementAsLastInLoop
  int branching(int[] a) {
    for (int i = 0; i < 10; i++) {
      if (i * i <= 25) {
        continue;
      }
      break;
    }
    for (int i : a) {
      if (i > 2) {
        continue;
      }
      return i;
    }
    while (a.length > 0) {
      a[0]++;
      continue;
    }
    do {
      a[0]++;
      break;
    } while (a.length > 0);
    for (int i : a) {
      if (i > 3) {
        break;
      }
    }
    for (int i : a) {
      break;
    }
    while (true) {
      throw new IllegalStateException();
    }
  }

  int branchingMore(int[] a) {
    while (a.length > 1) return 1;
    for (int i : a) {
      {
        break;
      }
    }
    for (int i : a) {
      switch (i) {
        default:
          break;
      }
    }
    for (int i : a) {
      a[0]++;
      if (i > 0) {
        break;
      } else {
        continue;
      }
    }
    for (int i : a) {
      try {
        a[0]++;
      } finally {
        break;
      }
    }
    return 0;
  }

  // TooFewBranchesForSwitch and SwitchDensity
  int switches(int k, String s) {
    switch (k) {
      case 1:
        k++;
        break;
      default:
        break;
    }
    switch (k) {
      case 1:
        k++;
        break;
      case 2:
        k--;
        break;
      default:
        break;
    }
    switch (k) {
      case 1:
      case 2:
        k++;
        break;
    }
    switch (k) {
      case 1, 2, 3:
        k++;
        break;
    }
    switch (k) {
      default:
        break;
    }
    switch (k) {
    }
    int r = switch (k) {
      case 1 -> 2;
      default -> 3;
    };
    int q = switch (k) {
      case 1, 2 -> 2;
      default -> 3;
    };
    switch (s) {
      case "a" -> k++;
      case "b" -> k--;
    }
    Object o = s;
    switch (o) {
      case String t -> k++;
      default -> k--;
    }
    switch (k) {
      case 1:
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        break;
      case 2:
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        break;
      case 3:
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        break;
    }
    return r + q;
  }

  int dense(int k) {
    switch (k) {
      case 1: {
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        break;
      }
      case 2:
        if (k > 0) {
          k++;
          k++;
          k++;
          k++;
          k++;
          k++;
          k++;
          k++;
          k++;
        }
        break;
      case 3:
        break;
    }
    switch (k) {
      case 1 -> {
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
      }
      case 2 -> {
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
      }
      default -> {
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
        k++;
      }
    }
    return k;
  }

  // AvoidArrayLoops
  void arrays(int[] a, int[] b, int[] c, List<Integer> l) {
    for (int i = 0; i < a.length; i++) {
      b[i] = a[i];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = a[c[i]];
    }
    for (int i = 0; i < a.length - 1; i++) {
      a[i] = a[i + 1];
    }
    for (int i = a.length - 1; i > 0; i--) {
      a[i] = a[i - 1];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = a[i];
      c[i] = a[i];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = a[i] + 1;
    }
    for (int i = 0; i < a.length; i++) {
      b[i + 2] = a[i];
    }
    for (int i = 0; i < a.length; i++) b[i] = a[i];
    int k = 0;
    while (k < a.length) {
      b[k] = a[k];
      k++;
    }
    for (int i : a) {
      b[i] = a[i];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = l.get(i);
    }
    for (int i = 0; i < a.length; i++) {
      this.field[i] = a[i];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = a[i];
      System.out.println(i);
    }
    do {
      b[k] = a[k];
    } while (k++ < 3);
    for (int i = 0; i < a.length; i++) {
      b[0] = a[i];
    }
    for (int i = 0; i < a.length; i++) {
      b[i] = a[0];
    }
    for (int i = 0, j = 0; i < a.length; i++) {
      b[j++] = a[i];
    }
  }

  // LabeledStatement
  void labels(int x) {
    lbl1:
    while (true) {
      lbl2:
      if (x == 3) {
        x++;
        break lbl2;
      }
      lbl3:
      {
        break lbl1;
      }
    }
    outer:
    for (int i = 0; i < 10; i++) {
      continue outer;
    }
    each:
    for (String s : names) {
      break each;
    }
    again:
    do {
      continue again;
    } while (x < 0);
    sw:
    switch (x) {
      default:
        break sw;
    }
  }

  // UnnecessaryBlock
  void blocks(boolean foo) {
    {
      System.out.println("Hello");
    }
    {
      int x = 1;
      System.out.println(x);
    }
    int x = 2;
    if (foo) {{
        int i = 1;
        System.out.println(i);
    }}
    if (foo) {
      int i = 1;
      System.out.println(i);
    }
    {
    }
    {
      class Local {}
    }
    synchronized (this) {
      {
        x++;
      }
    }
    switch (x) {
      case 1:
        {
          x++;
        }
        break;
      case 2: {
        int y = 3;
        break;
      }
      default:
    }
    Runnable r = () -> {
      {
        System.out.println();
      }
    };
    try {
      {
        x++;
      }
    } finally {
      {
        int z = 1;
      }
    }
    {
      {
        x++;
      }
      int w = 1;
    }
  }

  {
    {
      names.add("init");
    }
  }

  // WhileLoopWithLiteralBoolean
  void literalLoops(int k) {
    while (true) {
      break;
    }
    while (false) {
      k++;
    }
    do {
      k++;
    } while (true);
    do {
      k++;
    } while (false);
    do {
      k++;
    } while (false | false);
    do {
      k++;
    } while (false || false);
    do {
      k++;
    } while ((true));
    while ((false)) {
      k++;
    }
    do {
      k++;
    } while (true && true);
    do {
      k++;
    } while (k < 3 || true);
    while (false && false) {
      k++;
    }
    while (!true) {
      k++;
    }
  }

  // AvoidInstantiatingObjectsInLoops
  void instantiate(List<StringBuilder> out) {
    for (int i = 0; i < 3; i++) {
      StringBuilder b = new StringBuilder();
      out.add(new StringBuilder());
      b.append(i);
    }
    StringBuilder outside = new StringBuilder();
  }

  // VariableCanBeInlined
  int inline(int a) {
    int sum = a + 1;
    return sum;
  }

  String keep(String s) {
    String t = s.trim();
    t = t + "x";
    return t;
  }

  // UseArraysAsList
  List<String> copy(String[] array) {
    List<String> list = new ArrayList<>();
    for (String s : array) {
      list.add(s);
    }
    for (int i = 0; i < array.length; i++) {
      list.add(array[i]);
    }
    for (String s : array) {
      if (s.isEmpty()) {
        continue;
      }
      list.add(s);
    }
    return list;
  }
}
