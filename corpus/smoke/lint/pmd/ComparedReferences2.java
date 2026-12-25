package a;
import java.util.*;
class ComparedReferences2 { Object f; String s; static final Object A_B = 1; Object C1; Object Ab; Thread.State st; java.util.concurrent.TimeUnit tu; static final ComparedReferences2 I = null; enum E { A; boolean m(E e, Object o) { return this == e || this == o; } }
 public boolean equals(Object other) {
  if (this == other) return true;
  if (f == s) return true;
  Runnable r = () -> use(f == s);
  new Object() { void m() { use(f == s); } };
  return ((ComparedReferences2) other).f == f;
 }
 boolean equals(ComparedReferences2 other) {
  if (this == other) return true;
  return other.f == f;
 }
 boolean equals(Object a, Object b) {
  return a == b;
 }
 int compareTo(ComparedReferences2 o) {
  if (this == o) return 1; return 0;
 }
 boolean isSame(Object o) {
  return this == o;
 }
 void m(Object p) {
  use(p == A_B);
  use(p == ComparedReferences2.A_B);
  use(p == this.A_B);
  use(p == C1);
  use(p == Ab);
  use(p == st);
  use(tu == p);
  use(p == I);
  use(p == (A_B));
  use(p == (Object) A_B);
  use(A_B == A_B);
  use(p == x().A_B);
  use(p == x().foo.C1);
  use(p == st.NEW);
  use(p == String.CASE_INSENSITIVE_ORDER);
  use(p == Collections.EMPTY_LIST);
  use(p == Collections.emptyList());
  use(p == (p = f));
  use(p == (() -> { }));
  use(p == ComparedReferences2.this);
  use(p == p);
  use(p == null || p == f);
  use((p == f) == true);
  use(p == (Class<?>) f);
  use(p == (E) f);
  use(p == (Comparable) f);
  use(p == (Class<?>[]) f);
  use(p == (E[]) f);
  int X = 1; use(X == 1);
  use(p == (Unknown) f);
  use(p == (List<Unknown>) f);
  use(p == new Unknown());
  use(p == new int[] { 1 }[0]);
  switch (f) { case String q when q == s -> { } default -> { } }
  boolean z = p instanceof String q2 && q2 == s;
  use(p == switch (1) { default -> f; });
 }
 ComparedReferences2 x() { return null; } void use(boolean b) { }
}
class Co3 extends Unknown { void m(Co3 a, Co3 b) { x(a == b); } void n(Object a) { x(this == a); x(f == a); x(super.f == a); } }
class Co4 { public boolean equals(Object o) { return o == this || o == Co4.class; } boolean a(Object o) { return o == Co4.this; } }
interface Co5 { default boolean a(Object o) { return this == o; } }
class Co6 { static class In { boolean b(Object o) { return o == new Co6() { }; } } Object o = new Object() { boolean x = o == this; public boolean equals(Object z) { return z == this; } }; }
