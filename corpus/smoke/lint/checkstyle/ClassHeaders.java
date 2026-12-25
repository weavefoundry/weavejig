package com.example.smoke.lint.checkstyle;
class ClassHeaders { }
class A1
    extends B { }
class A2 extends B
    implements C { }
class A3 extends B implements C
{ }
class A4 implements B,
    C { }
class A5
    extends B implements C { }
class A6 implements C,
    D { }
class A7
    implements C,
    D { }
class A8 extends B<X,
    Y> { }
class A9 extends B<X,
    Y> implements C { }
class B1<T,
    U> extends B { }
class B2<T,
    U>
    extends B { }
interface B3 extends B,
    C { }
interface B4
    extends B, C { }
enum B5
    implements C { }
enum B6 implements C,
    D { }
record B7(int a,
    int b) { }
record B8(int a,
    int b) implements C { }
record B9(int a,
    int b)
    implements C { }
record C1(int a) implements C,
    D { }
class C2 extends Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    implements C { }
class C3
    extends Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    implements C { }
class C4 extends Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb implements C { }
public
class C5 { }
public
class C6 extends B { }
@A
class C7 extends B { }
class
    C8 extends B { }
class C9 // x
{ }
class D1 extends B // x
{ }
class D2
    extends B
{ }
sealed class D3 permits
    B { }
sealed class D4 extends B permits C,
    D { }
sealed class D5
    extends B permits C { }
sealed class D6 extends B
    permits C { }
class D7 implements C<X,
    Y>, D { }
class D8 implements C<X,
    Y>,
    D { }
class D9
    extends B
    implements C,
        D { }
class E1<T extends X,
    U> { }
class E2 extends /* x */
    B { }
class E3 extends
    B { }
class E4 implements
    B { }
class E5
    extends B<X,
        Y> implements C { }
@interface E6
{ }
class E7
    extends
        B { }
interface E8<T,
    U>
    extends B { }
