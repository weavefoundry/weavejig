package probe.pmd;

import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Probes for the PMD rules about fields, initializers and singletons. */
public class ClassDesign5 {

  // --- AvoidStringBufferField ---

  private StringBuffer buffer;
  private final StringBuilder builder = new StringBuilder();
  static StringBuilder shared;
  private java.lang.StringBuilder qualified;
  private StringBuilder[] array;
  private List<StringBuilder> list;
  private String text;

  void locals() {
    StringBuilder local = new StringBuilder();
    local.append(1);
  }

  // --- AvoidFieldNameMatchingTypeName ---

  int classDesign5;
  int CLASSDESIGN5;
  int classDesign;

  static class Inner {
    int inner;
    int classDesign5;
    static final int INNER = 1;
  }

  interface Operation {
    int OPERATION = 1;
  }

  enum Kind {
    KIND;
    int kind;
  }

  record Pair(int pair, int other) {}

  // --- AvoidMessageDigestField ---

  private MessageDigest digest;
  private static MessageDigest sharedDigest;
  private java.security.MessageDigest qualifiedDigest;
  private List<MessageDigest> digests;

  // --- NonStaticInitializer, DoubleBraceInitialization ---

  {
    text = "initialized";
  }

  static {
    shared = new StringBuilder();
  }

  List<String> doubleBrace =
      new ArrayList<String>() {
        {
          add("a");
        }
      };

  Map<String, String> doubleBraceMap = new HashMap<>() {{
    put("a", "b");
  }};

  List<String> withMethod =
      new ArrayList<String>() {
        {
          add("a");
        }

        @Override
        public int size() {
          return 0;
        }
      };

  List<String> twoInitializers =
      new ArrayList<String>() {
        {
          add("a");
        }

        {
          add("b");
        }
      };

  List<String> emptyBody = new ArrayList<String>() {};

  List<String> withField =
      new ArrayList<String>() {
        int count;

        {
          add("a");
        }
      };

  enum WithInitializer {
    ONE {
      {
        System.out.println();
      }
    };

    {
      System.out.println();
    }
  }

  // --- ConstantsInInterface ---

  interface OnlyConstants {
    int ONE = 1;
    String TWO = "two", THREE = "three";
  }

  interface WithMethod {
    int ONE = 1;

    void work();
  }

  interface WithDefaultMethod {
    int ONE = 1;

    default void work() {}
  }

  interface WithStaticMethod {
    int ONE = 1;

    static void work() {}
  }

  interface WithNested {
    int ONE = 1;

    class Nested {}
  }

  @interface Annotation {
    int ONE = 1;
  }

  // --- ProtectedMemberInFinalClass ---

  static final class Final {
    protected int field;
    protected static int staticField;

    protected Final() {}

    protected void method() {}

    protected static void staticMethod() {}

    @Override
    protected Object clone() {
      return this;
    }

    protected class Nested {}

    public void open() {}
  }

  static final class FinalExtending extends ArrayList<String> {
    protected int field;

    protected FinalExtending() {}

    protected void method() {}

    @Override
    protected void removeRange(int from, int to) {}
  }

  static final class FinalImplementing implements Runnable {
    protected void method() {}

    @Override
    public void run() {}
  }

  static class NotFinal {
    protected int field;
  }

  enum FinalEnum {
    ONE;
    protected int field;

    protected void method() {}
  }

  record FinalRecord(int x) {
    protected void method() {}
  }

  // --- FinalParameterInAbstractMethod ---

  interface Abstracts {
    void process(final Object arg);

    void plain(Object arg);

    default void withBody(final Object arg) {}

    static void staticWithBody(final Object arg) {}
  }

  abstract static class AbstractClass {
    abstract void process(final Object arg, final int other);

    abstract void spread(
        final Object arg,
        Object plain,
        final int other);

    void concrete(final Object arg) {}

    native void nativeMethod(final Object arg);
  }
}
