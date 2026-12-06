package com.example.smoke.lint.takeover;

import java.util.Map;

class HiddenFieldSetters<T> {
  private Map<String, String> meta;
  private int a;
  private int b;
  private int c;
  private int d;
  public HiddenFieldSetters<T> setMeta(Map<String, String> meta) { this.meta = meta; return this; }
  public HiddenFieldSetters setA(int a) { this.a = a; return this; }
  public HiddenFieldSetters<?> setB(int b) { this.b = b; return this; }
  public com.example.smoke.lint.takeover.HiddenFieldSetters<T> setC(int c) { this.c = c; return this; }
  public Object setD(int d) { this.d = d; return this; }
  static class In<U> {
    private int x;
    private int y;
    private int z;
    public In<U> setX(int x) { this.x = x; return this; }
    public HiddenFieldSetters.In<U> setY(int y) { this.y = y; return this; }
    public HiddenFieldSetters<U> setZ(int z) { this.z = z; return null; }
  }
}
