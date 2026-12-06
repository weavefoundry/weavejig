package com.example.smoke.lint.takeover;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Probes of the rules about statements and expressions. */
public class Statements {
  int field;

  void catches() {
    try {
      run();
    } catch (RuntimeException e) {
      field = 1;
    } catch (Exception e) {
      field = 2;
    } catch (Error | AssertionError e) {
      field = 3;
    } catch (Throwable e) {
      field = 4;
    }
    try {
      run();
    } catch (IllegalStateException | java.lang.Throwable e) {
      field = 5;
    }
  }

  void run() throws Exception {}

  void throwsError() throws Error {}

  void throwsRuntime() throws RuntimeException, java.lang.Throwable {}

  void throwsFine() throws java.io.IOException {}

  @Override
  public String toString() throws RuntimeException {
    return "";
  }

  @Override
  protected void finalize() throws Throwable {}

  void labels(int n) {
    outer:
    for (int i = 0; i < n; i++) {
      inner: while (true) {
        break outer;
      }
    }
  }

  void loops(int n, int[] values) {
    for (int i = 0; i < n; i++) {
      i++;
      i = i + 1;
      i += 2;
    }
    for (int i = 0, j = 0; i < n; i++) {
      j++;
      --i;
    }
    for (int i = 0; i < n; ) {
      i++;
    }
    for (int value : values) {
      value = 0;
      value++;
    }
    for (int i = 0; i < n; i++) {
      Runnable r = () -> { int i2 = 0; i2++; };
      for (int k = 0; k < n; k++) {
        i--;
      }
    }
    int outside = 0;
    for (; outside < n; outside++) {
      outside++;
    }
  }

  int parameters(int a, int b, int[] c, Statements d) {
    a = 1;
    b++;
    --b;
    c[0] = 1;
    d.field = 2;
    a += b;
    Runnable r = () -> { int local = 0; local = 1; };
    java.util.function.IntUnaryOperator op = x -> x = 1;
    java.util.function.IntBinaryOperator op2 = (int x, int y) -> { y++; return x; };
    return a;
  }

  Statements(int field) {
    field = 3;
    this.field = field;
  }

  void braces() {
    List<String> list = new ArrayList<String>() {{ add("a"); }};
    Map<String, String> map = new HashMap<>() {
      {
        put("a", "b");
      }
    };
    Map<String, String> fine = new HashMap<>() {
      {
        put("a", "b");
      }

      int extra;
    };
    Object plain = new Object() {};
    Object method = new Object() {
      void m() {}
    };
    Object two = new Object() {
      {}
      {}
    };
  }

  int hex = 0x1f + 0X1F + 0xabcdefL + 0xABCDEFL + 0x1.fp1 > 0 ? 0xcafe : 0xCAFE;
  long binary = 0b1010 + 0xFFl + 0xffL;
  float hexFloat = 0x1.Fp1f + 0x1.fP1F;
}
