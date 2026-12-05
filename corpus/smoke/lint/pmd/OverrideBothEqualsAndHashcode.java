package pmd;

class OverrideBothEqualsAndHashcode {
  static class OnlyHash { public int hashCode() { return 1; } }
  static class OnlyEquals { public boolean equals(Object o) { return true; } }
  static class OnlyHashAnnotated { @Override public int hashCode() { return 1; } }
  static class OnlyHashExtends extends OnlyEquals { public int hashCode() { return 1; } }
  static class OnlyEqualsExtends extends OnlyHash { public boolean equals(Object o) { return true; } }
  static class OnlyHashImplements implements Comparable<OnlyHashImplements> {
    public int hashCode() { return 1; }
    public int compareTo(OnlyHashImplements o) { return 0; }
  }
  static class OnlyEqualsImplements implements Runnable {
    public boolean equals(Object o) { return true; }
    public void run() {}
  }
  abstract static class AbstractEquals { public abstract boolean equals(Object o); }
  abstract static class AbstractHash { public abstract int hashCode(); }
  abstract static class BothAbstract { public abstract boolean equals(Object o); public abstract int hashCode(); }
  abstract static class EqualsAbstractHash {
    public boolean equals(Object o) { return true; }
    public abstract int hashCode();
  }
  interface I { boolean equals(Object o); }
  interface J { int hashCode(); }
  enum En { A; public int hashCode2() { return 1; } }
  record R(int a) { public boolean equals(Object o) { return true; } }
  record R2(int a) { public int hashCode() { return 1; } }
  static class Overload { public boolean equals(OnlyHash o) { return true; } }
  static class Native { public native int hashCode(); }
  static class StaticEq { public static boolean equals(Object o) { return true; } }
  void m() {
    Object a = new Object() { public int hashCode() { return 1; } };
    Object b = new Object() { public boolean equals(Object o) { return true; } };
  }
}
