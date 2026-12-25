import java.text.*;
import java.util.*;
abstract class A0 implements Comparable<A0> { }
class A1 implements Comparable<A1> { public int compareTo(A1 o) { return 0; } }
class A2 implements Comparable<A2> { public int compareTo(A2 o) { return 0; } public boolean equals(Object o) { return true; } }
class A3 implements Comparable<A3> { public int compareTo(A3 o) { return 0; } public int hashCode() { return 1; } }
class A4 implements Comparable<A4> { public int compareTo(A4 o) { return 0; } public int hashCode() { return 1; } public boolean equals(Object o) { return true; } }
record R1(int a) implements Comparable<R1> { public int compareTo(R1 o) { return 0; } }
record R2(int a) implements Comparable<R2> { public int compareTo(R2 o) { return 0; } public int hashCode() { return 1; } }
record R3(int a) implements Comparable<R3> { public int compareTo(R3 o) { return 0; } public boolean equals(Object o) { return true; } }
interface I1 extends Comparable<I1> { }
class A5 implements I1 { public int compareTo(I1 o) { return 0; } }
class A6 extends A1 { }
class A7 extends A1 { public int hashCode() { return 1; } }
class A8 implements java.lang.Comparable { public int compareTo(Object o) { return 0; } }
enum E1 { X; public int foo() { return 1; } }
class A9 { Object o = new Comparable<String>() { public int compareTo(String o) { return 0; } }; }
class A10 implements Comparable<A10> { public int compareTo(A10 o) { return 0; } public boolean equals(A10 o) { return true; } public int hashCode() { return 1; } }
abstract class A11 implements Comparable<A11> { public abstract int hashCode(); public abstract boolean equals(Object o); }
class A12 extends Unknown implements Comparable<A12> { public int compareTo(A12 o) { return 0; } }
class A13 extends Date { }
class A14 implements Comparable<A14>, Unknown2 { public int compareTo(A14 o) { return 0; } public boolean equals(java.lang.Object o) { return true; } }
class A15 extends Object { class In implements Comparable<In> { public int compareTo(In o) { return 0; } } }
class A16 implements java.util.concurrent.Delayed { public int compareTo(java.util.concurrent.Delayed o) { return 0; } }
class A17 extends A4 implements Comparable<A4> { public boolean equals(Object o) { return true; } }
class A18 implements Comparable<A18> { public int compareTo(A18 o) { return 0; } public int hashCode(int x) { return 1; } static boolean equals(Object a, Object b) { return true; } }
@SuppressWarnings("x")
public
class A19 implements Comparable<A19> { public int compareTo(A19 o) { return 0; } }
class A20 { void f() { class L implements Comparable<L> { public int compareTo(L o) { return 0; } } } }
enum E2 implements Unknown2 { Y { public boolean equals2(Object o) { return true; } } }
class A1b implements Comparable<A1b> { public int compareTo(A1b o) { return 0; } }
class A4b implements Comparable<A4b> { public int compareTo(A4b o) { return 0; } public int hashCode() { return 1; } public boolean equals(Object o) { return true; } }
class B1 extends A1b { public int compareTo(A1b o) { return 0; } }
class B2 extends A4b { public int compareTo(A4b o) { return 0; } }
class B3 extends A4b implements Comparable<A4b> { public int hashCode() { return 1; } }
abstract class B4 implements Comparable<B4> { public abstract int compareTo(B4 o); }
abstract class B5 implements Comparable<B5> { public boolean equals(Object o) { return true; } }
interface B6 extends Comparable<B6> { default int compareTo(B6 o) { return 0; } }
interface B6b extends Comparable<B6b> { default int compareTo(B6b o) { return 0; } boolean equals(Object o); }
class B7 extends ArrayList<String> implements Comparable<B7> { public int compareTo(B7 o) { return 0; } }
class B8 extends ArrayList<String> implements Comparable<B8> { public int compareTo(B8 o) { return 0; } public boolean equals(Object o) { return true; } }
class B9 extends Thread implements Comparable<B9> { public int compareTo(B9 o) { return 0; } }
class C1 implements Comparable<C1> { public int compareTo(Object o) { return 0; } }
class C2 implements Comparable<C2> { public int compareTo(C2 o, int b) { return 0; } }
class C3 implements Comparable { public int compareTo(C3 o) { return 0; } }
class C4 implements Comparator<C4> { public int compareTo(C4 o) { return 0; } }
class C5 extends Base { public int compareTo(C5 o) { return 0; } }
abstract class Mid implements Comparable<Mid> { }
class C6 extends Mid { public int compareTo(Mid o) { return 0; } }
class C7 extends Mid { public int compareTo(Mid o) { return 0; } public int hashCode() { return 1; } }
class C8<T> implements Comparable<T> { public int compareTo(T o) { return 0; } }
class C9<T extends Number> implements Comparable<C9<T>> { @Override public int compareTo(final C9<T> o) { return 0; } }
class D1 extends C9 { public int hashCode() { return 1; } }
class D2 extends Mid2 implements Comparable<D2> { public boolean equals(Object o) { return true; } public int compareTo(D2 o) { return 0; } }
class Mid2 { public int hashCode() { return 1; } }
class D3 extends Mid2 implements Comparable<D3> { public int compareTo(D3 o) { return 0; } }
class D4 extends Mid4 implements Comparable<D4> { public int compareTo(D4 o) { return 0; } }
class Mid4 { public int hashCode() { return 1; } public boolean equals(Object o) { return true; } }
abstract class D5 implements Comparable<D5> { public int hashCode() { return 1; } }
class D6 { Comparable<String> c = o -> 1; }
class D7 implements Comparable<D7> { public final int compareTo(D7 o) { return 0; } protected final boolean equals(D7 o) { return true; } }
class D8 extends Date implements Comparable<Date> { public int compareTo(Date o) { return 0; } }
class D9 extends Unknown implements Comparable<D9> { public int compareTo(D9 o) { return 0; } public int hashCode() { return 1; } }
class F1 implements Comparable<Unknown> { public int compareTo(Unknown o) { return 0; } }
class F2 implements Comparable<List<String>> { public int compareTo(List<String> o) { return 0; } }
class F4 implements Unknown { public int compareTo(F4 o) { return 0; } }
class F5 extends Mid5 { public int hashCode() { return 1; } }
class Mid5 implements Comparable<Mid5> { public int compareTo(Mid5 o) { return 0; } public int hashCode() { return 1; } public boolean equals(Object o) { return true; } }
class F6 extends Mid { public int hashCode() { return 1; } }
