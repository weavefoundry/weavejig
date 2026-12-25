package com.example.smoke.lint.checkstyle;

import java.util.*;

public class RecordsAndNumbers {
  sealed interface S permits S1, S2 {}
  record S1(int a) implements S {}
  record S2(String b, Object o) implements S {
    public String b() { return b; }
    @Override public Object o() { return o; }
    public String b(int x) { return b; }
    int a() { return 1; }
  }
  sealed interface T permits T1, Other {}
  final class T1 implements T {}
  sealed class U permits RecordsAndNumbers.V {}
  final class V extends U {}
  sealed class W permits Y {}
  static final class Y extends W {}

  record G<T>(T t) {}

  void nums() {
    long a = 0XFFl; long b = 0B1; double c = 1E3; double d = 1e3D; float e = 1.0F; double f = 0x1P3; double g = 0X1P3F;
    int h = 0xAB; int i = 0xABCDEF; double j = 1D; float k = 0XF; double l = 0x1p3D; long m = 1L; double n = 1.E5F; int o = 0xE; int q = 0xEF; int r=0XE; double dd = 0X.8P1D;
    double s = 1E3 + 1E4;
  }

  int sw(Object o, int k, String s) {
    switch (o) {
      case S1 x: 
        if (x.a > 1) { return 1; }
        break;
      case S2(String b, Object z):
        if (b == null) { foo(); }
        break;
      case G<?> g when g.t == null:
        if (g.t == null) { foo(); }
        break;
      default:
        break;
    }
    switch (o) {
      case S1 x -> { if (x.a > 1) { return 1; } }
      case S2 x -> { if (x.a() > 1) { return 1; } else { foo(); } }
      case G<?> x -> { if (x.t == null) return 1; }
      case String x -> { if (x == null) { foo(); } foo(); }
      case Integer x when x > 1 -> { if (x > 2) { foo(); } }
      case Long _ -> { if (k > 1) { foo(); } }
      case Double x -> { if (k > 1) { foo(); } }
      case RecordsAndNumbers x -> { ; }
      default -> { if (k > 1) { foo(); } }
    }
    switch (s) {
      case "a": return 1;
      case "b": return 2;
    }
    switch (s) {
      case "a" -> foo();
      case null, default -> foo();
    }
    switch (s) {
      case "a" -> foo();
      default -> foo();
      case null -> foo();
    }
    switch (k) { case 1: foo(); break; default: }
    switch (k) { case 1: foo(); default: }
    switch (k) { case 1: case 2: foo(); break; case 3: return 1; default: throw new RuntimeException(); }
    switch (k) { case 1: if (k > 1) { break; } else { foo(); } break; }
    switch (k) { case 1: if (k > 1) { break; } foo(); case 2: }
    switch (k) { case 1: while (true) { foo(); } case 2: foo(); }
    switch (k) { }
    switch (k) { default: }
    switch (k) { default: foo(); }
    switch (k) { case 1: { foo(); break; } case 2: { foo(); } }
    switch (k) { case 1: { foo(); } break; case 2: { foo(); } }
    int y = switch (k) { case 1: yield 1; case 2: foo(); yield 3; default: yield 2; };
    int y2 = switch (k) { case 1: foo(); case 2: foo(); yield 3; default: yield 2; };
    switch (k) { case 1: if (k > 1) return 1; else return 2; case 2: foo(); }
    switch (k) { case 1: try { return 1; } finally { foo(); } case 2: foo(); }
    switch (k) { case 1: try { return 1; } catch (Exception e) { foo(); } case 2: foo(); }
    switch (k) { case 1: synchronized (this) { return 1; } case 2: foo(); }
    for (;;) { switch (k) { case 1: continue; case 2: foo(); } }
    switch (k) { case 1: switch (k) { case 1: break; } case 2: foo(); }
    switch (k) { case 1: switch (k) { case 1: return 1; default: return 2; } case 2: foo(); }
    switch (k) { case 1: do { return 1; } while (true); case 2: foo(); }
    switch (k) { case 1: int z = 1; break; case 2: foo(); break; }
    switch (k) { case 1: foo(); break; case 2: }
    switch (k) { case 1: foo(); /* fall through */ case 2: }
    switch (k) { case 1: if (k > 1) { break; } foo(); break; case 2: }
    switch (k) { case 1: for (;;) { break; } case 2: }
    switch (k) { case 1: ; case 2: }
    lab: switch (k) { case 1: break lab; case 2: }
    return 0;
  }
  void foo() {}
  void nulls(Object o, Object p) {
    if (o != null && o instanceof String) {}
    if (o instanceof String && o != null) {}
    if (null != o && o instanceof String) {}
    if (o != null && foo2() && o instanceof String) {}
    if (o != null && p instanceof String) {}
    if ((o != null) && (o instanceof String)) {}
    if (o == null || o instanceof String) {}
    if (o == null || !(o instanceof String)) {}
    if (o != null || o instanceof String) {}
    if (this.toString() != null && this.toString() instanceof String) {}
    if (p.equals(o) && o != null && o instanceof String) {}
    boolean b = o != null && o instanceof String s && s.isEmpty();
    b = o != null && (o instanceof String || o instanceof Integer);
    b = o != null && (p != null && o instanceof String);
    b = (o != null && p != null) && o instanceof String;
    b = o != null ? o instanceof String : false;
    b = o != null && !(o instanceof String);
    b = o != null & o instanceof String;
    b = p != null || o != null && o instanceof String;
    while (o != null && o instanceof String) {}
    assert o != null && o instanceof String;
    foo3(o != null && o instanceof String);
    b = this.x != null && this.x instanceof String;
    b = arr[0] != null && arr[0] instanceof String;
    b = o != null && o instanceof final String t && t != null;
    b = o instanceof String && p instanceof String && o != null;
    b = o != null && p != null && p instanceof String && o instanceof String;
  }
  Object x; Object[] arr;
  boolean foo2() { return true; } void foo3(boolean b) {}
  void gen(Object o, G<String> g) {
    if (o instanceof G<?>(var t)) {}
    if (g instanceof G<String>(String t)) {}
    if (g instanceof G<String>(var t)) {}
    if (g instanceof G(var t)) {}
    if (o instanceof G<?>(G<?>(var t))) {}
    switch (g) { case G<String>(var t) -> foo(); case G<String> gg -> foo(); default -> foo(); }
  }
}
