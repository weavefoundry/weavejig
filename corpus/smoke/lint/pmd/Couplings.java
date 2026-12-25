package a;

import java.util.*;
import org.x.*;

// With one type more than are fine, but for the last few, that have just as
// many as are.

class Coupled1 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; int a; String b; Integer c; Foo d; List<String> e; Bar[] f;
}

class Coupled2 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; void m(Foo p, Bar q) { }
}

class Coupled3 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; void m() { Foo a; Bar b; Baz c; }
}

class Coupled4 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; Object a; Map<Foo, Bar> b;
}

class Coupled5 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  ZzA zz1; ZzB zz2; Coupled5 a;
}

class Coupled6 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; org.x.Foo a; Foo b; org.y.Foo c;
}

class Coupled7 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; void m() { for (Foo f : x) { } for (Foo2 i = null; ; ) { } try (Foo3 z = null) { } catch (Foo4 e) { } catch (Foo5 | Foo6 e) { } }
}

class Coupled8 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15;
  ZzA zz1; ZzB zz2; void m() { Runnable r = () -> { Foo f; }; y((Bar b) -> 1); new Object() { Foo2 a; Foo3 m(Foo4 p) { } }; }
}

class Coupled9 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; Coupled9(Foo f) { Bar b; }
}

class Coupled10 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; <T extends Foo> T m(T t, List<? extends Bar> l) { return null; }
}

class Coupled11 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; void a(Foo... f) { } void b(Foo f) { }
}

class Coupled12 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; @Ann Foo a; @Ann2(Foo2.class) void m() { }
}

class Coupled13 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15;
  ZzA zz1; ZzB zz2; Map.Entry a; Entry b; Outer.In2 c; Outer.In3 d;
}

class Coupled14 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; void m() { for (Foo f : x) { } }
}

class Coupled15 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  ZzA zz1; ZzB zz2; void m() { try { } catch (Foo4 e) { } }
}

class Coupled16 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; void m() { new Object() { Foo2 m() { } }; }
}

class Coupled17 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  ZzA zz1; ZzB zz2; class In { Foo a; }
}

class Coupled18 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; Map.Entry a; java.util.Map.Entry b; Map.Entry<String, String> c;
}

class Coupled19 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; java.lang.reflect.Method a; java.lang.Thread.State b; Thread.State c; java.lang.ref.Reference d; Override e;
}

class Coupled20 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  ZzA zz1; ZzB zz2; Class<Foo> a; Comparable<Foo> b; Iterable<Bar> c;
}

class Coupled21 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; <T> void m(T a) { } <T> void m2(T b) { } <U> void m3(U b) { }
}

class Coupled22 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; void m(Coupled22 this, Foo a) { } Foo2 b() { return null; }
}

class Coupled23 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; int[] a; long[][] b; String[][] c; Object[] d; List[] e;
}

class Coupled24 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  ZzA zz1; ZzB zz2; ZzB z; D1 y;
}

class Coupled25 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; Collection<? extends Foo> a; Collection<? extends Foo> b; Collection<?> c;
}

class Coupled26<T> {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; Z2 b; Coupled26 c;
}

class Coupled27 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; Z2 b; void m(int[] a, String... b) { }
}

class Coupled28 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  org.y.Z1 a; Z2 b; Z1 c;
}

class Coupled29 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  Z1 a[]; Z2 b; Z1[] c;
}

class Coupled30 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  Z1 m()[] { } Z2 b; Z1[] c;
}

class Coupled31 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; void m() { Z2 b[] = null, c = null; }
}

class Coupled32 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; Z2 b; record R(Foo a) { }
}

class Coupled33 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  Z1 a; Z2 b; void m() { enum E { A; Foo m(Goo g) { } } }
}

class Coupled34 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; Z2 b; void m() { interface I { Foo m(Goo g); } }
}

class Coupled35 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18; F19 f19;
  Z1 a; Z2 b;
}

class Coupled36 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  Z1 a; Z2 b; record R(Foo a) { static Goo x; Hoo b() { } }
}

class Coupled37 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  Z1 a; Z2 b; @interface An { Foo a(); Goo g = null; }
}

class Coupled38 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15;
  ZzA zz1; ZzB zz2; org.x.Foo a; Foo b; org.y.Foo c;
}

class Coupled39 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; void m() { for (Foo f : x) { } }
}

class Coupled40 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17;
  ZzA zz1; ZzB zz2; java.lang.reflect.Method a;
}

class Coupled41 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16;
  ZzA zz1; ZzB zz2; Goo<Bar, Baz> a; Goo<Bar,Baz> b; Goo<Bar, ?> c;
}

class Coupled42 {
  F1 f1; F2 f2; F3 f3; F4 f4; F5 f5; F6 f6; F7 f7; F8 f8; F9 f9; F10 f10; F11 f11; F12 f12; F13 f13; F14 f14; F15 f15; F16 f16; F17 f17; F18 f18;
  Z1 a; void m() { Z2 b[] = null, c = null; }
}
