package com.example.smoke.lint.takeover;

import java.util.List;

/** Probes of the rules about how types and their members are declared. */
public class Declarations {
  abstract class AbstractGood {}

  abstract class Bad {}

  class AbstractNotAbstract {}

  abstract static class AbstractNested {
    abstract void run();
  }

  class NoConstructor {
    int x;
  }

  class WithConstructor {
    WithConstructor() {}
  }

  class CallsSuper extends NoConstructor {
    CallsSuper() {
      super();
    }

    CallsSuper(int x) {
      super();
      this.x = x;
    }
  }

  class QuietException extends Exception {
    private int code;
    private final String reason = "";
    int line;
  }

  class NotAnError {
    private int code;
  }

  class ParseError extends Error {
    private List<String> lines;
  }

  class Derived extends QuietException {
    private int more;
  }

  interface Shape {
    int SIDES = 4;
    public static final int CORNERS = 4;

    void draw();

    public abstract void erase();

    class Helper {}

    public static class Other {}

    interface Inner {}

    static interface InnerStatic {}

    enum Kind { A }

    static enum KindStatic { A }
  }

  enum Level {
    LOW;

    static enum Nested { A }

    static interface Marker {}

    static record Pair(int a, int b) {}
  }

  record Point(int x, int y) {
    static enum Axis { X, Y }

    static record Inner(int a) {}

    static interface Visitor {}
  }

  class Early {
    class First {}

    int afterFirst;

    void method() {}

    class Last {}
  }

  static class HasMain {
    public static void main(String[] args) {}
  }

  static class NotMain {
    public static void main(int args) {}

    static void main(String[] args) {}

    public void main(String... args) {}
  }

  static class VarargsMain {
    public static void main(String... args) {}
  }
}
