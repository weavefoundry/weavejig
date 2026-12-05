package lint.pmd;

import static java.lang.Math.abs;
import static java.lang.Math.max;
import static java.lang.Math.min;
import static java.lang.Math.round;
import static java.lang.Math.floorMod;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.BitSet;
import java.util.Calendar;
import java.util.Collection;
import java.util.Collections;
import java.util.Comparator;
import java.util.Date;
import java.util.Deque;
import java.util.EnumMap;
import java.util.EnumSet;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.NavigableMap;
import java.util.Objects;
import java.util.Optional;
import java.util.PriorityQueue;
import java.util.Queue;
import java.util.Random;

// Probes for the metrics rules, PMD side: 30 imports, 5 of them static,
// a class with too many fields and methods, an enum with too many public
// constants, and methods too complex, too long and nested too deep.
public class Metrics {
  static final int LIMIT = 3;
  static int shared;
  ArrayList<String> f0;
  Object[] f1 = Arrays.asList(1).toArray();
  BitSet f2;
  Calendar f3;
  Collection<String> f4;
  List<String> f5 = Collections.emptyList();
  Comparator<String> f6;
  Date f7;
  Deque<String> f8;
  EnumMap<Locale.Category, String> f9;
  EnumSet<Locale.Category> f10;
  HashMap<String, String> f11;
  HashSet<String> f12;
  Iterator<String> f13;
  LinkedHashMap<String, String> f14;
  LinkedList<String> f15;
  static final Object[] USES = {
    Map.class, NavigableMap.class, Objects.class, Optional.class,
    PriorityQueue.class, Queue.class, Random.class,
  };

  int getShared() {
    return shared;
  }

  void setShared(int value) {
    shared = value;
  }

  boolean isShared() {
    return shared > 0;
  }

  // A getter with two statements is counted.
  int getTwice() {
    int twice = shared * 2;
    return twice;
  }

  int plain0(int x) {
    return abs(x) + max(x, 0) + min(x, 0) + round(x) + floorMod(x, 3);
  }

  int plain1(int x) {
    return abs(x) + max(x, 1) + min(x, 1) + round(x) + floorMod(x, 3);
  }

  int plain2(int x) {
    return abs(x) + max(x, 2) + min(x, 2) + round(x) + floorMod(x, 3);
  }

  int plain3(int x) {
    return abs(x) + max(x, 3) + min(x, 3) + round(x) + floorMod(x, 3);
  }

  int plain4(int x) {
    return abs(x) + max(x, 4) + min(x, 4) + round(x) + floorMod(x, 3);
  }

  int plain5(int x) {
    return abs(x) + max(x, 5) + min(x, 5) + round(x) + floorMod(x, 3);
  }

  int plain6(int x) {
    return abs(x) + max(x, 6) + min(x, 6) + round(x) + floorMod(x, 3);
  }

  int plain7(int x) {
    return abs(x) + max(x, 7) + min(x, 7) + round(x) + floorMod(x, 3);
  }

  int tangled(int a, int b, boolean c, boolean d) {
    int result = 0;
    if (a > 0 && b > 0) {
      if (c) {
        if (d || a > b) {
          result++;
        } else if (a == b) {
          if (c && d) {
            result--;
          }
        }
      }
    }
    for (int i = 0; i < a; i++) {
      if (i % 2 == 0) {
        continue;
      }
      result += i;
    }
    while (b > 0) {
      b -= c ? 1 : 2;
    }
    switch (a) {
      case 1:
        result += 1;
        break;
      case 2:
        result += 2;
        break;
      default:
        result += 3;
    }
    try {
      result /= b;
    } catch (ArithmeticException e) {
      result = -1;
    }
    return result > LIMIT ? tangled(a - 1, b, c, d) : result;
  }

  int longWinded(int seed) {
    int total = seed;
    total += 1;
    total += 2;
    total += 3;
    total += 4;
    total += 5;
    total += 6;
    total += 7;
    total += 8;
    total += 9;
    total += 10;
    total += 11;
    total += 12;
    total += 13;
    total += 14;
    total += 15;
    total += 16;
    total += 17;
    total += 18;
    total += 19;
    total += 20;
    total += 21;
    total += 22;
    total += 23;
    total += 24;
    total += 25;
    total += 26;
    total += 27;
    total += 28;
    total += 29;
    total += 30;
    total += 31;
    total += 32;
    total += 33;
    total += 34;
    total += 35;
    total += 36;
    total += 37;
    total += 38;
    total += 39;
    total += 40;
    total += 41;
    total += 42;
    total += 43;
    total += 44;
    total += 45;
    total += 46;
    total += 47;
    total += 48;
    total += 49;
    total += 50;
    total += 51;
    total += 52;
    total += 53;
    total += 54;
    total += 55;
    total += 56;
    total += 57;
    total += 58;
    return total;
  }

  int recursive(int n) {
    if (n <= 1) {
      return 1;
    }
    return n * this.recursive(n - 1);
  }
}

// 45 constants, each a public member.
enum ManyConstants {
  C0, C1, C2, C3, C4, C5, C6, C7, C8,
  C9, C10, C11, C12, C13, C14, C15, C16, C17,
  C18, C19, C20, C21, C22, C23, C24, C25, C26,
  C27, C28, C29, C30, C31, C32, C33, C34, C35,
  C36, C37, C38, C39, C40, C41, C42, C43, C44
}

// Just under every limit: ten methods, fifteen fields, 44 public members.
class JustUnder {
  int field0;
  int field1;
  int field2;
  int field3;
  int field4;
  int field5;
  int field6;
  int field7;
  int field8;
  int field9;
  int field10;
  int field11;
  int field12;
  int field13;
  int field14;
  public void method0() {}

  public void method1() {}

  public void method2() {}

  public void method3() {}

  public void method4() {}

  public void method5() {}

  public void method6() {}

  public void method7() {}

  public void method8() {}

  public void method9() {}

  public int a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19;
}
