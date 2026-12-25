package a;
import java.util.*;
import java.util.function.*;
import org.x.Foreign;
interface F1 { void a(); }
interface F2 { void a(); void b(); }
interface F3 { }
interface F4 { void a(); default void b() { } static void c() { } private void d() { } }
interface F5 { void a(); boolean equals(Object o); }
interface F6 { boolean equals(Object o); }
interface F7 { void a(); String toString(); int hashCode(); }
interface F8 extends F1 { }
interface F9 extends F1 { void b(); }
interface F10 extends F1 { void a(); }
interface F11 extends F1 { default void a() { } }
interface F12 extends F1 { default void a() { } void b(); }
interface F13 extends Foreign { void a(); }
interface F14 extends Foreign { }
interface F15 extends Runnable { }
interface F16 extends Runnable { void x(); }
interface F17 extends Function<String, String> { String apply(String s); }
interface F18<T> { <R> R a(T t); }
interface F19 { int A = 1; void a(); class C { } }
@FunctionalInterface interface F20 { void a(); }
@Deprecated interface F21 { void a(); }
@SuppressWarnings("all") interface F22 { void a(); }
sealed interface F23 permits C23 { void a(); } final class C23 implements F23 { public void a() { } }
@interface F24 { int a(); }
interface F25 extends Comparable<F25> { }
interface F26 extends Comparator<String> { }
interface F27 extends List<String> { }
interface F28 extends F1, F2 { }
interface F29 extends F1, Runnable { }
interface F30 { void a(String s); void a(int s); }
interface F31 { Object clone(); }
interface F32 { void a(); Object clone(); void finalize(); }
interface F33 extends java.io.Closeable { }
interface F34 extends F8 { }
interface F35<T> extends Consumer<T> { void accept(T t); }
interface F36<T> extends Consumer<T> { void accept(String t); }
interface F37 extends F18<String> { <R> R a(String t); }
class G { interface H { void a(); } private interface I { void a(); } void m() { interface J { void a(); } } }
non-sealed interface F38 extends F39 { } sealed interface F39 permits F38 { void a(); }
interface F40 { abstract void a(); }
interface F41 { @Deprecated void a(); }
interface F42 extends F1 { void a(int x); }
interface F43 extends java.io.Serializable, Runnable { }
interface F44 extends Iterable<String> { }
interface F45 extends AutoCloseable { void close(); }
