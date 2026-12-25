package a;
interface A1 { void a(); default void b() { } }
interface A2 { void a(); static void c() { } }
interface A3 { void a(); private void d() { } }
interface A4 { void a(); private static void d() { } }
interface A5 { static void c() { } }
interface A6 { private void d() { } }
interface A7 extends A3 { }
interface A8 extends A3 { void a(); }
