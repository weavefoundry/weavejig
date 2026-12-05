package com.example.smoke.lint.checks;

import java.io.IOException;
import java.util.function.IntSupplier;

// Probes for the metrics rules, Checkstyle side: complexity, nesting,
// counts and lengths, each just over its default limit and, where it fits,
// just under it.
public class Metrics {
  boolean a;
  boolean b;
  boolean c;
  boolean d;

  boolean operators(boolean e) {
    boolean three = a && b || c;
    boolean four = a && b || c & d;
    if (a
        && b && c || d) {
      three = !three;
    }
    four = a ^ b | c && d || e;
    return three
        && four;
  }

  // Inside `equals`, Checkstyle counts nothing.
  @Override
  public boolean equals(Object other) {
    return other instanceof Metrics m && m.a == a && m.b == b && m.c == c && m.d == d;
  }

  @Override
  public int hashCode() {
    return a ? 1 : 0;
  }

  int nesting(int n) {
    int found = 0;
    if (a) {
      if (b) {
        if (c) {
          found++;
        }
      } else if (d) {
        if (c) {
          found--;
        }
      } else {
        if (c) {
          found += 2;
        }
      }
    }
    for (int i = 0; i < n; i++) {
      for (int j = 0; j < n; j++) {
        for (int k : new int[] {i, j}) {
          found += k;
        }
      }
    }
    try {
      try {
        try {
          found /= n;
        } finally {
          found++;
        }
      } catch (ArithmeticException e) {
        found = 0;
      }
    } finally {
      found--;
    }
    return found;
  }

  int returns(int n) {
    if (n < 0) {
      return -1;
    }
    if (n == 0) {
      return 0;
    }
    return 1;
  }

  void voidReturns(int n) {
    if (n < 0) {
      return;
    }
    if (n == 0) {
      return;
    }
    a = true;
  }

  void throwsMany() throws IOException, IllegalStateException, IllegalArgumentException,
      UnsupportedOperationException, ArithmeticException {
    a = false;
  }

  private void throwsManyPrivately() throws IOException, IllegalStateException,
      IllegalArgumentException, UnsupportedOperationException, ArithmeticException {
    a = false;
  }

  int branches(int n) {
    int r = 0;
    if (n > 0) {
      r += 0;
    }
    if (n > 1) {
      r += 1;
    }
    if (n > 2) {
      r += 2;
    }
    if (n > 3) {
      r += 3;
    }
    if (n > 4) {
      r += 4;
    }
    if (n > 5) {
      r += 5;
    }
    if (n > 6) {
      r += 6;
    }
    if (n > 7) {
      r += 7;
    }
    if (n > 8) {
      r += 8;
    }
    if (n > 9) {
      r += 9;
    }
    return r;
  }

  int statements(int n) {
    int r = n;
    r += 0;
    r += 1;
    r += 2;
    r += 3;
    r += 4;
    r += 5;
    r += 6;
    r += 7;
    r += 8;
    r += 9;
    r += 10;
    r += 11;
    r += 12;
    r += 13;
    r += 14;
    r += 15;
    r += 16;
    r += 17;
    r += 18;
    r += 19;
    r += 20;
    r += 21;
    r += 22;
    r += 23;
    r += 24;
    r += 25;
    r += 26;
    r += 27;
    r += 28;
    r += 29;
    r += 30;
    r += 31;
    r += 32;
    r += 33;
    r += 34;
    r += 35;
    r += 36;
    r += 37;
    r += 38;
    r += 39;
    r += 40;
    r += 41;
    r += 42;
    r += 43;
    r += 44;
    r += 45;
    r += 46;
    r += 47;
    r += 48;
    r += 49;
    r += 50;
    r += 51;
    return r;
  }

  Runnable anonymous() {
    return new Runnable() {
      int count;

      void step0() {
        count++;
      }
      void step1() {
        count++;
      }
      void step2() {
        count++;
      }
      void step3() {
        count++;
      }
      void step4() {
        count++;
      }
      void step5() {
        count++;
      }
      void step6() {
        count++;
      }
      void step7() {
        count++;
      }
      void step8() {
        count++;
      }

      @Override
      public void run() {
        step0();
      }
    };
  }

  IntSupplier lambda() {
    return () -> {
      int r = 0;
      r += 0;
      r += 1;
      r += 2;
      r += 3;
      r += 4;
      r += 5;
      r += 6;
      r += 7;
      r += 8;
      return r;
    };
  }
}

record Wide(int c1, int c2, int c3, int c4, int c5, int c6, int c7, int c8, int c9) {}

record Narrow(int c1, int c2, int c3, int c4, int c5, int c6, int c7, int c8) {}

interface ManyMethods {
  void m0(); void m1(); void m2(); void m3(); void m4(); void m5(); void m6(); void m7();
  void m8(); void m9(); void m10(); void m11(); void m12(); void m13(); void m14(); void m15();
  void m16(); void m17(); void m18(); void m19(); void m20(); void m21(); void m22(); void m23();
  void m24(); void m25(); void m26(); void m27(); void m28(); void m29(); void m30(); void m31();
  void m32(); void m33(); void m34(); void m35(); void m36(); void m37(); void m38(); void m39();
  void m40(); void m41(); void m42(); void m43(); void m44(); void m45(); void m46(); void m47();
  void m48(); void m49(); void m50(); void m51(); void m52(); void m53(); void m54(); void m55();
  void m56(); void m57(); void m58(); void m59(); void m60(); void m61(); void m62(); void m63();
  void m64(); void m65(); void m66(); void m67(); void m68(); void m69(); void m70(); void m71();
  void m72(); void m73(); void m74(); void m75(); void m76(); void m77(); void m78(); void m79();
  void m80(); void m81(); void m82(); void m83(); void m84(); void m85(); void m86(); void m87();
  void m88(); void m89(); void m90(); void m91(); void m92(); void m93(); void m94(); void m95();
  void m96(); void m97(); void m98(); void m99(); void m100();
}

// Creates objects of eight classes, and names 21.
class Coupled {
  Object a = new java.util.Random();
  Object b = new java.util.Date();
  Object c = new java.util.Scanner("");
  Object d = new java.util.StringJoiner(",");
  Object e = new java.util.Vector<String>();
  Object f = new java.util.Stack<String>();
  Object g = new java.util.ArrayDeque<String>();
  Object h = new java.util.PriorityQueue<String>();
  java.util.Iterator<String> i;
  java.util.ListIterator<String> j;
  java.util.Enumeration<String> k;
  java.util.Locale l;
  java.util.Currency m;
  java.util.UUID n;
  java.util.TimeZone o;
  java.util.Calendar p;
  java.util.Timer q;
  java.util.TimerTask r;
  java.util.Formatter s;
  java.util.Properties t;
  java.util.BitSet u;
  // Neither counts: the class itself, and what is in java.lang.
  Coupled self = new Coupled();
  java.lang.Thread thread = new java.lang.Thread();
}
