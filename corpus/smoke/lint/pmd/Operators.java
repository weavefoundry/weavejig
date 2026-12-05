package pmd;

import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Probes for the rules about operators, conditions and assignments. */
public class Operators {
  static final int LIMIT = 10;
  int field;
  Object ref;
  Object[] array;

  void literals(int i, double d, String s, char c, boolean b, long l, Object o) {
    if (i == 10) {}
    if (i == LIMIT) {}
    if (i == -1) {}
    if (i == 0) {}
    if (i != 1) {}
    if (d > 0.0) {}
    if (d > 0) {}
    if (c == 'x') {}
    if (s.equals("lit")) {}
    if (s == null) {}
    if (b == true) {}
    if (l > 0L) {}
    if (l == -1L) {}
    if (i == -2) {}
    if (i == +0) {}
    if (i == pos() + 5) {}
    if (i == 5 && "none".equals(s)) {}
    if (i > 3 || i < -4) {}
    if (!(i > 7)) {}
    if ((i) > (8)) {}
    if (pos(9) > i) {}
    if (s.length() > 2) {}
    if (array[1] == o) {}
    if (i == 0x00) {}
    if (i == 00) {}
    if (b ? i == 11 : i == 12) {}
    if (i > 1) {
    } else if (i > 13) {
    }
    while (i > 14) {}
    boolean t = i > 15 ? true : false;
    if (o instanceof String str && str.length() > 16) {}
    if (i == -(1)) {}
    if (d == -1.0) {}
    if (d == 0.0f) {}
    if (i == 0_0) {}
    if (s == "") {}
    if (list().size() == 17) {}
    if (pos(i == 18 ? 1 : 2) > i) {}
    if (i
        == 19) {}
  }

  void reassign(int a, String b, final int c, int[] d, Object e, int unused) {
    a = 1;
    a = 2;
    b = b.trim();
    d[0] = 1;
    d = null;
    e = this;
    int local = 0;
    local = 1;
    field = 2;
    Runnable r =
        () -> {
          int x = 0;
          x = 1;
        };
    java.util.function.IntUnaryOperator f =
        (v) -> {
          v = v + 1;
          return v;
        };
    java.util.function.IntUnaryOperator g = v -> v++;
  }

  void reassignInc(int a, int b, int c, int d) {
    a++;
    --b;
    c += 2;
    if (d > 1) {
      d = 0;
    }
  }

  Operators(int a) {
    a = 2;
    this.field = a;
  }

  void catchParam() {
    try {
      pos();
    } catch (RuntimeException e) {
      e = null;
    }
  }

  void nulls(Object p, boolean b) {
    Object x = null;
    x = new Object();
    x = null;
    ref = null;
    this.ref = null;
    array[0] = null;
    final Object y;
    y = null;
    Object z = b ? null : p;
    z = b ? null : p;
    z = b ? p : null;
    z = (null);
    pos(z = null);
    Object w, v;
    w = v = null;
    x = b ? (Object) null : p;
    use(null);
    if (x == null) {}
    Object q;
    q = null;
  }

  Object confusing(int x, int y, Object o, boolean b) {
    if (x != y) {
      pos();
    } else {
      pos(1);
    }
    if (x != y) {
      pos();
    }
    if (!b) {
      pos();
    } else {
      pos(1);
    }
    if (o != null) {
      pos();
    } else {
      pos(1);
    }
    if (o == null) {
      pos();
    } else {
      pos(1);
    }
    if (x != y && !b) {
      pos();
    } else {
      pos(1);
    }
    if (x != y || b) {
      pos();
    } else {
      pos(1);
    }
    if (x != y) {
      pos();
    } else if (b) {
      pos(1);
    }
    if (b) {
      pos();
    } else if (x != y) {
      pos(1);
    } else {
      pos(2);
    }
    if (!(x == y)) {
      pos();
    } else {
      pos(1);
    }
    if ((x != y)) {
      pos();
    } else {
      pos(1);
    }
    if (null != o && !b) {
      pos();
    } else {
      pos(1);
    }
    int t1 = x != y ? 1 : 2;
    int t2 = !b ? 1 : 2;
    int t3 = o != null ? 1 : 2;
    int t4 = (x != y) ? 1 : 2;
    int t5 = x == y ? 1 : 2;
    return x != y ? o : null;
  }

  void loops(List<String> list, int[] xs) {
    for (String s : list) {
      s = s.trim();
      use(s);
      s = s.toUpperCase();
    }
    for (int i = 0; i < 10; i++) {
      if (xs[i] > 0) {
        i++;
      }
      i = 5;
      i += 2;
      --i;
      xs[i] = 2;
    }
    for (int i = 0, j = 0; i < 10; i++) {
      j++;
    }
    int k;
    for (k = 0; k < 10; k++) {
      k++;
    }
    for (int i = 0; i < 10; ) {
      i++;
    }
    for (int i = 0; i++ < 10; ) {
      use(i);
    }
    for (int i = 0; i < 10; i++) {
      Runnable r =
          () -> {
            int j = 0;
            j++;
          };
      for (int j = 0; j < i; j++) {
        i--;
      }
    }
    for (int x : xs) {
      x++;
    }
    for (final String s : list) {
      use(s);
    }
    for (int i = 0; i < 10; i++) {
      for (String s : list) {
        s = "a" + i;
      }
    }
    for (int j = xs.length; --j > 0; ) {
      use(j);
    }
    for (int j = xs.length; j > 0; ) {
      use(j--);
    }
  }

  int pos(int... a) {
    return 0;
  }

  List<String> list() {
    return null;
  }

  void use(Object o) {}
}

/** Expressions that can be shorter, and statements that do nothing. */
class OperatorsMore {
  int field;

  void empty(int i, String s, char c, Object o) {
    String a = "" + 123;
    String b = 123 + "";
    String d = "" + i;
    String e = s + "";
    String f = "a" + "" + i;
    String g = "" + "";
    String h = ("") + i;
    s += "";
    use("" + c);
    String k = i + "" + o;
    String m = """
        """ + i;
    String n = "" + i + "";
  }

  void collapse(boolean x, boolean y) {
    if (x) {
      if (y) {
        use(1);
      }
    }
    if (x) {
      if (y) {
        use(1);
      } else {
        use(2);
      }
    }
    if (x) {
      if (y) {
        use(1);
      }
    } else {
      use(2);
    }
    if (x) {
      if (y) {
        use(1);
      }
      use(3);
    }
    if (x) if (y) use(1);
    if (x) {
      // comment
      if (y) use(1);
    }
    if (x) {
      use(0);
    } else if (y) {
      if (x) {
        use(1);
      }
    }
    if (x) {
      {
        if (y) {
          use(1);
        }
      }
    }
    if (x) {
      if (y) {
        if (x) {
          use(1);
        }
      }
    }
  }

  void equalsNull(Object o, String s) {
    if (o.equals(null)) {}
    if (s.equals((null))) {}
    if (o.equals(null, null)) {}
    if (equals(null)) {}
    if (this.equals(null)) {}
    if (s.equalsIgnoreCase(null)) {}
    boolean b = !o.equals(null);
    if (java.util.Objects.equals(o, null)) {}
  }

  void unary(int i, boolean b) {
    int a = - -1;
    int c = + - +1;
    int z = ~~2;
    boolean d = !!true;
    boolean e = !!!b;
    int f = ~-2;
    int g = -~7;
    int h = -(-i);
    int k = -(+(i));
    int m = - --i;
    int n = -i++;
    int p = ~i;
    boolean q = !(!b);
    int r = -(i - -1);
    int s = (-(-i));
    int t = +-i;
  }

  void jumbled(int n) {
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; k++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; k++, i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; i += 2) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; k = i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      while (i < n) {
        for (int k = 0; k < n; i++) {
          use(k);
        }
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; ++i) {
        use(k);
      }
    }
    for (int i = 0; i < n; ) {
      for (int k = 0; k < n; i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i += 1) {
      for (int k = 0; k < n; i++) {
        use(k);
      }
    }
  }

  void ret(int i) {
    if (i > 2) {
      return;
    }
    use(i);
    return;
  }

  void ret2(int i) {
    if (i > 2) {
      use(i);
      return;
    } else {
      use(2);
      return;
    }
  }

  void ret3(int i) {
    for (int k = 0; k < i; k++) {
      return;
    }
    try {
      use(1);
      return;
    } catch (RuntimeException e) {
      return;
    } finally {
      use(2);
    }
  }

  void ret4(int i) {
    switch (i) {
      case 1:
        use(1);
        return;
      default:
        return;
    }
  }

  void ret5(int i) {
    Runnable r =
        () -> {
          use(1);
          return;
        };
    Runnable q = () -> { return; };
    synchronized (this) {
      return;
    }
  }

  OperatorsMore() {
    use(1);
    return;
  }

  void ret6(int i) {
    switch (i) {
      case 1 -> {
        use(1);
        return;
      }
      default -> {
        return;
      }
    }
  }

  void ret7(int i) {
    while (i > 0) {
      i--;
      return;
    }
    if (i > 2) {
      return;
    }
  }

  void ret8(int i) {
    label:
    {
      return;
    }
  }

  void ret9(int i) {
    if (i > 2) {
      return;
    } else if (i > 1) {
      use(i);
    }
    do {
      return;
    } while (i > 0);
  }

  boolean inversion(int a, int b, boolean c, Object o) {
    if (!(a == b)) {}
    if (!(a < b)) {}
    if (!(a != b)) {}
    if (!(a >= b)) {}
    if (!(c && a > b)) {}
    if (!(o instanceof String)) {}
    if (!((a == b))) {}
    boolean r = !(a <= b);
    return !(a > b);
  }

  boolean ternary(boolean c, boolean d, Boolean e) {
    boolean a = c ? true : d;
    boolean b = c ? false : d;
    boolean f = c ? d : true;
    boolean g = c ? d : false;
    boolean h = c ? true : false;
    boolean i = c ? (true) : d;
    Object j = c ? d : e;
    Boolean k = c ? e : true;
    Object m = c ? "a" : true;
    return c ? !d : false;
  }

  void conditional(Object x, Object y, String s) {
    if (x != null && x instanceof String) {}
    if (x instanceof String && x != null) {}
    if (null != x && x instanceof String) {}
    if (x == null || !(x instanceof String)) {}
    if (x != null && y instanceof String) {}
    if (x != null && s != null && x instanceof String) {}
    if (x != null && (x instanceof String)) {}
    if (this.field != 0 && x != null && x instanceof String str) {}
    boolean b = x != null && x instanceof String;
    if (x == null || x instanceof String) {}
    if (x != null || x instanceof String) {}
    if ((x != null) && x instanceof String) {}
  }

  void unconditional(boolean b) {
    if (true) {}
    if (false) {}
    if ((true)) {}
    if (!true) {}
    if (true && b) {}
    if (Boolean.TRUE) {}
    if (b) {
    } else if (true) {
    }
    while (true) {
      break;
    }
    boolean c = true ? b : false;
  }

  void use(Object... o) {}
}

/** Null checks, assignments to self, and `null` for a collection. */
class OperatorsNulls {
  int field;
  Object ref;
  final Object fin;
  static Object stat;

  OperatorsNulls(Object o) {
    this.ref = null;
    ref = null;
    fin = null;
    stat = null;
  }

  void lit(int i, double d, String s, long l) {
    if ((i == 10)) {}
    if (i == -2) {}
    if (i == pos() + 5) {}
    if (i == 5 && "none".equals(s)) {}
    if (i == -1 && d > 0) {}
    if (i == -1) {}
    if (i == 0) {}
    if (i == 2) {}
    if (l == 2L) {}
    if (d == 2.0) {}
    if (i == 3) {}
    if (s.equals("x")) {}
    if (pos(7) > 1) {}
    if (i > 1 + 1) {}
    if (true) {}
    if (s == null) {}
    if (i == 0 + 0) {}
    if (i == 0 || i == -1) {}
    if (i == (short) 4) {}
    if (!(i == 6)) {}
  }

  void nulls(Object p, boolean b) {
    Object x = p;
    Object y = p;
    x = y = null;
    Runnable r = () -> ref = null;
    x =
        b
            ? null
            : p;
    x = b ? p : b ? null : p;
    Object u;
    if (b) {
      u = p;
    } else {
      u = null;
    }
    Object w;
    w = p;
    w = null;
    Object v;
    use(v = null);
    for (Object q = p; q != null; q = null) {}
    Object t;
    try {
      t = p;
    } catch (RuntimeException e) {
      t = null;
    }
    Object[] arr = new Object[1];
    arr[0] = null;
    ref
        = null;
  }

  void jumbled(int n) {
    int i;
    for (i = 0; i < n; i++) {
      for (int k = 0; k < n; i++) {
        use(k);
      }
    }
    int m = 0;
    for (; m < n; ) {
      for (int k = 0; k < n; m++) {
        use(k);
      }
    }
    for (int a = 0, b = 0; a < n; a++) {
      for (int k = 0; k < n; b++) {
        use(k);
      }
    }
    for (int a = 0; a < n; a++) {
      for (int k = 0; k < n; k++) {
        for (int j = 0; j < n; a++) {
          use(k);
        }
      }
    }
    for (int a = 0; a < n; m++) {
      for (int k = 0; k < n; m++) {
        use(k);
      }
    }
    for (String s : list()) {
      for (int k = 0; k < n; n++) {
        use(k);
      }
    }
  }

  void broken(String s, Object o, List<String> list) {
    if (s != null || !s.equals("")) {}
    if (s == null && s.equals("")) {}
    if (s != null && !s.equals("")) {}
    if (s == null || s.equals("")) {}
    if (s.equals("a") && s != null) {}
    if (s.equals("a") || s == null) {}
    if (s != null && s.equals("a")) {}
    if (o.hashCode() == 1 && o != null) {}
    if (list.get(0).isEmpty() && list.get(0) != null) {}
    if (s == null && s.length() == 0) {}
    if (s == null || s.length() == 0) {}
    if (o == null && use(o)) {}
    if (this.ref == null && this.ref.hashCode() == 1) {}
    if (s != null || s.length() > 1) {}
    if (s.length() > 1 && null != s) {}
    if (use(s) && s != null) {}
    if (s.length() > 1 && o != null && s != null) {}
  }

  void idem(int a, int[] xs, OperatorsNulls other) {
    int x = 2;
    x = x;
    a = a;
    field = field;
    this.field = this.field;
    this.field = field;
    field = this.field;
    xs[0] = xs[0];
    other.field = other.field;
    this.field = other.field;
    x = (x);
    x += x;
    int field = 1;
    this.field = field;
  }

  int[] arr() { return null; }
  Collection<String> coll() { return null; }
  List<String> lst() { return null; }
  Map<String, String> map() { return null; }
  Set<String> set() { return null; }
  java.util.ArrayList<String> al() { return null; }
  Object obj() { return null; }
  String str() { return null; }
  String[][] arr2(boolean b) {
    if (b) {
      return null;
    }
    return (null);
  }
  List<String> viaLambda() {
    java.util.function.Supplier<Object> s = () -> { return null; };
    return b() ? null : lst();
  }
  Iterable<String> it() { return null; }
  java.util.Iterator<String> iter() { return null; }
  Other other() { return null; }
  java.util.Optional<String> opt() { return null; }
  boolean b() { return false; }

  int pos(int... a) { return 0; }
  List<String> list() { return null; }
  boolean use(Object... o) { return true; }
}

/** Edges: what counts as an operand, a loop variable, a value that may be null. */
class OperatorsEdges {
  void lit(int i, boolean[] flags, String s, Object o) {
    if (flags[1]) {}
    if ("x".equals(s)) {}
    if (!"y".equals(s)) {}
    if (("z").equals(s)) {}
    if ("w".equals(s) == true) {}
    if ("v".length() == i) {}
    if (s.equals("u")) {}
    if ("t".isEmpty()) {}
    if (flags[i]) {}
    if ("r".equals(s) && i == 3) {}
    if (o == "q") {}
    if ("p" instanceof Object) {}
    if (5 > i) {}
    if (use("o")) {}
    if (((i == 12))) {}
    if ("n".concat("m").isEmpty()) {}
  }

  void jumbled(int n) {
    for (int i = 0; i < n; i++) {
      for (i++; i < n; i++) {
        use(i);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; i < n; i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n && i < n; i++) {
        use(k);
      }
    }
    for (int i = 0; i < n; i++) {
      for (; n > 0; i++) {
        use(i);
      }
    }
    int m;
    for (int i = 0; i < n; i++) {
      for (m = 0; m < n; i++) {
        use(i);
      }
    }
    for (int i = 0; i < n; i++) {
      for (int k = 0; k < n; k += i) {
        use(k);
      }
    }
  }

  Object ternary(boolean c, Boolean e, int i) {
    Boolean a = c ? true : null;
    Boolean b = c ? null : false;
    Object d = c ? 1 : true;
    Object f = c ? true : i;
    boolean g = c ? true : e;
    boolean h = c ? true : use(1);
    Boolean k = c ? Boolean.TRUE : false;
    return c ? (Boolean) null : true;
  }

  List<String> ret(boolean b) {
    List<String> result = null;
    if (b) {
      result = list();
    }
    return result;
  }

  List<String> ret2(boolean b) {
    List<String> result = null;
    if (b) {
      result = list();
    } else {
      result = list();
    }
    return result;
  }

  List<String> ret3(boolean b) {
    List<String> result = list();
    if (b) {
      result = null;
    }
    return result;
  }

  List<String> ret4(boolean b) {
    List<String> result = null;
    result = list();
    return result;
  }

  List<String> ret5(boolean b) {
    List<String> result;
    result = null;
    return (result);
  }

  List<String> field;

  List<String> ret6(boolean b) {
    field = null;
    return field;
  }

  List<String> ret7(List<String> p) {
    p = null;
    return p;
  }

  List<String> ret8(boolean b) {
    List<String> result = null;
    while (b) {
      result = list();
    }
    return result;
  }

  List<String> ret9(boolean b) {
    List<String> result = null;
    try {
      result = list();
    } catch (RuntimeException e) {
      use(e);
    }
    return result;
  }

  List<String> ret10(boolean b) {
    List<String> result = null;
    List<String> other = result;
    return other;
  }

  List<String> list() { return java.util.Collections.emptyList(); }
  boolean use(Object... o) { return true; }
}
