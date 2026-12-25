package com.example.smoke.lint.checkstyle;
public class Patterns {
  Object f; static Object sf;
  void nulls(Object o, Object p, boolean q) {
    boolean b;
    b = p != null || o != null && o instanceof String;
    b = p != null || (o != null && o instanceof String);
    b = q || o != null && o instanceof String;
    b = o != null && o instanceof String || q;
    b = (o != null && o instanceof String) || q;
    b = !(o != null && o instanceof String);
    b = q ? o != null && o instanceof String : q;
    b = o != null && (q || o instanceof String);
    b = o != null && (o instanceof String && q);
    b = o != null && (q && p.equals(o instanceof String));
    b = o != null && !!(o instanceof String);
    b = o != null && (o instanceof String) == q;
    b = o != null && foo(o instanceof String);
    b = o != null && q || o instanceof String;
    b = (o != null || q) && o instanceof String;
    b = (q && o != null) && (q && o instanceof String);
    b = o != null && o instanceof String && o != null;
    b = o != (null) && o instanceof String;
    b = (o) != null && (o) instanceof String;
    b = o != null && o.f instanceof String;
    b = f != null && this.f instanceof String;
    b = o instanceof String && (o != null || q);
    b = o != null && (o instanceof String ? q : q);
    Runnable r = () -> { if (o != null && o instanceof String) {} };
    b = o != null && p instanceof String && q && o instanceof String t && t != null;
    b = q && o != null && o instanceof String;
    b = o != null && (o instanceof String || p instanceof String);
    b = o != null && (p instanceof String || o instanceof String);
    return;
  }
  boolean ret(Object o) { return o != null && o instanceof String; }
  boolean ret2(Object o) { return o == null || o != null && o instanceof String; }
  boolean ret3(Object o) { return o == null && o instanceof String; }
  void fin(Object o, boolean q) {
    if (o instanceof String s) { s = ""; }
    if (o instanceof String s) { foo(s); }
    if (o instanceof String s && s.isEmpty() && (s = "") != null) { }
    if (!(o instanceof String s)) { return; }
    s = "";
    if (o instanceof String s2) { s2 += ""; }
    if (o instanceof Integer i) { i++; }
    if (o instanceof Integer i) { --i; }
    if (o instanceof String t) { Runnable r = () -> { String u = t; }; }
    if (o instanceof String t) { } else { String t = ""; t = ""; }
    if (o instanceof @Foo String t) { }
    if (o instanceof final String t) { }
    if (o instanceof S2(String a, final Object c)) { a = ""; }
    if (o instanceof S2(String a, S1(int _))) { }
    if (o instanceof S2(_, _)) { }
    if (o instanceof String _) { }
    while (o instanceof String w) { w = ""; }
    while (!(o instanceof String w)) { }
    w = "";
    boolean b = o instanceof String z ? (z = "") == null : q;
    if (o instanceof String t) { t.f = 1; }
    if (o instanceof int[] t) { t[0] = 1; }
    if (o instanceof String t) { this.t = 1; }
    if (o instanceof String t) { foo(t); }
    if (o instanceof String t) { (t) = ""; }
    if (o instanceof String t) { foo(t); } t = "";
    for (; o instanceof String t; t = "") { }
  }
  String t;
  void nested(Object o) {
    if (o instanceof G<G<String>>(G<String>(var t))) {}
    if (o instanceof G<?, String>(var t)) {}
    if (o instanceof G<? extends String>(var t)) {}
    if (o instanceof G<G<?>>(var t)) {}
    if (o instanceof G<int[]>(var t)) {}
    if (o instanceof p.G<String>(var t)) {}
    if (o instanceof G<String>.H(var t)) {}
    if (o instanceof G<String>.H<String>(var t)) {}
    switch (o) { case G<String>(var t) when t == null -> foo(); case G<String, String>(G<String>(var x), int y) -> foo(); }
    if (o instanceof G<String> t) {}
    if (o instanceof G<@A String>(var t)) {}
    if (o instanceof
        G<String>(var t)) {}
  }
}
