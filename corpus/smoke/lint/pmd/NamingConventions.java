package lint.pmd;

import java.io.Serializable;
import java.util.List;
import java.util.function.BiFunction;
import java.util.function.Function;

// Probes for PMD's naming conventions: every kind of name, broken once.
public class NamingConventions<T_1, U> implements Serializable {
  private static final long serialVersionUID = 1L;
  public static final int public_constant = 1;
  static final int package_constant = 2;
  private static final int PRIVATE_CONSTANT = 3, private_constant = 4;
  final int Final_Field = 5;
  static int Static_Field = 6;
  int Default_Field = 7;
  int okField, Not_Ok;

  NamingConventions(int Ctor_Param, final int Final_Ctor_Param) {}

  <M_1, N> void method(int Method_Param, final int Final_Param, int... Var_Args) {
    int Local_Var = 1;
    final int Final_Var = 2;
    for (int Loop_Var = 0; Loop_Var < 1; Loop_Var++) {}
    for (String Each_Var : List.of("a")) {}
    for (final String Final_Each : List.of("a")) {}
    try (java.io.StringReader Resource_Var = new java.io.StringReader("")) {
      Local_Var++;
    } catch (RuntimeException | java.io.IOException Catch_Param) {
      Local_Var--;
    }
    Function<String, String> f = Lambda_Param -> Lambda_Param;
    BiFunction<String, String, String> g = (Lambda_A, Lambda_B) -> Lambda_A;
    BiFunction<String, String, String> h = (String Typed_A, final String Typed_B) -> Typed_A;
    BiFunction<String, String, String> v = (var Var_A, var Var_B) -> Var_A;
    Object o = f;
    if (o instanceof String Pattern_Var) {}
    switch (o) {
      case Integer Case_Var -> {}
      default -> {}
    }
    class Local_Class {}
  }

  void receiver(NamingConventions<T_1, U> this, int ok) {}

  interface bad_Interface {
    int interface_constant = 1;
    int INTERFACE_CONSTANT = 2;
  }

  enum bad_Enum {
    GOOD,
    bad_constant;
    int Enum_Field;
  }

  @interface bad_Annotation {
    int annotation_constant = 1;

    int Element_Name() default 1;
  }

  record bad_Record<R_1>(int Component_Name, int ok) {
    static int Record_Static;

    bad_Record(int Compact_Param) {
      this(Compact_Param, 0);
    }
  }

  abstract static class bad_Abstract {}

  static class bad_Nested {}

  static class Utility_class {
    static int f() {
      return 1;
    }
  }

  static class Not_utility {
    static int f() {
      return 1;
    }

    void g() {}
  }

  static final class Private_only {
    private static int f() {
      return 1;
    }
  }

  static class With_main {
    public static void main(String[] args) {}
  }

  static class With_ctor {
    private With_ctor() {}

    static void f() {}
  }

  static class Extends_utility extends Not_utility {
    static void h() {}
  }
}
