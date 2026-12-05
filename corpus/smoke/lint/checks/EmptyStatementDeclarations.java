package checks;
import java.util.List;;
;
class EmptyStatementDeclarations {
  ;
  int f;;
  void m() {}
  ;
  class In { };
  enum E { A; ; }
  enum F { A, ; int f; }
  enum G { ; int f; }
  interface I { ; }
  record R(int a) { ; }
  @interface An { ; }
  Object o = new Object() { ; };
}
;
interface J { void m(); ; };
