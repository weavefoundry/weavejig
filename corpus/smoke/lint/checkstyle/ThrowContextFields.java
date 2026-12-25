package com.example.smoke.lint.checkstyle;
class ThrowContextFields { void m(int a) { try { } catch (E e) { int b = a; throw new E(b); } } }
class XZ1 { void m(int a) { try { } catch (E e) { int b = foo(a + 1); throw new E(b); } } }
class XZ2 { void m(int a) { try { } catch (E e) { int b = foo(e); throw new E(b); } } }
class XZ3 { void m(int a) { try { } catch (E e) { int b; b = a; throw new E(b); } } }
class XZ4 { void m(int a) { try { } catch (E e) { int b = a; int c = b; throw new E(c); } } }
class XZ5 { void m(int a) { try { } catch (E e) { int c = 1, b = a; throw new E(b); } } }
class XZ6 { void m(int a) { try { } catch (E e) { int c = 1, b = a; throw new E(c); } } }
class XZ7 { void m(int a) { try { } catch (E e) { if (x) { int b = a; } throw new E(b); } } }
class XZ8 { void m(int a) { try { } catch (E e) { if (x) { int b = a; throw new E(b); } } } }
class XZ9 { void m(int a) { try { } catch (E e) { int b = a; if (x) { throw new E(b); } } } }
class XZ10 { void m(int a) { try { } catch (E e) { for (int b : a) { throw new E(b); } } } }
class XZ11 { void m(int a) { try { } catch (E e) { for (int b = a; ; ) { throw new E(b); } } } }
class XZ12 { void m(int a) { try { } catch (E e) { try (Foo b = a) { throw new E(b); } } } }
class XZ13 { void m(int a) { try { } catch (E e) { if (a instanceof Foo b) { throw new E(b); } } } }
class XZ14 { void m(int a) { try { } catch (E e) { throw new E(b); int b = a; } } }
class XZ15 { void m(int a) { try { } catch (E e) { foo(b -> { throw new E(a); }); } } }
class XZ16 { void m(int a) { try { } catch (E e) { foo(b -> { }); throw new E(b); } } }
class XZ17 { void m(int a) { try { } catch (E e) { Object b = new Foo() { int c = a; }; throw new E(c); } } }
class XZ18 { void m(int a) { try { } catch (E e) { Object b = () -> { int c = a; }; throw new E(b); } } }
class XZ19 { void m(int a) { try { } catch (E e) { Object b = () -> { int c = a; }; throw new E(c); } } }
class XZ20 { void m(int a) { try { } catch (E e) { int b = 1; try { } catch (F f) { int c = b; throw new E(c); } } } }
class XZ21 { void m(int a) { try { } catch (E e) { int b = a; try { } catch (F f) { int c = 1; throw new E(b); } } } }
class XZ22 { void m() { try { } catch (E e) { int a = 1; int b = a; throw new E(b); } } }
class XZ23 { int a; void m() { try { } catch (E e) { int b = a; throw new E(b); } } }
class XZ24 { int a; void m() { try { } catch (E e) { int b = this.a; throw new E(b); } } }
class XZ25 { int a; void m() { try { } catch (E e) { String b = "x" + e.getMessage() + a; throw new E(b, e); } } }
class XZ26 { int a; void m() { try { } catch (E e) { String b = foo(() -> { return a; }); throw new E(b, e); } } }
class XZ27 { int a; void m() { try { } catch (E e) { int c = a; new Foo() { void x() { throw new E(c); } }; } } }
class XZ28 { int a; void m() { try { } catch (E e) { a b = c; throw new E(b); } } }
class XZ29 { int a; void m() { try { } catch (E e) { foo(b -> { throw new E(b); }); } } }
class XZ30 { void m() { try { } catch (E e) { int b = 1; throw new E("a"); } } }
class XZ31 { void m(int a) { try { } catch (E e) { int d = b; int b = a; throw new E(d); } } }
class XZ32 { void m(int a) { try { } catch (E e) { int d = a; { int d = 1; } throw new E(d); } } }
class XZ33 { void m(int a) { try { } catch (E e) { StringBuilder b = new StringBuilder(); b.append(a); throw new E(b); } } }
class XZ34 { void m(int a) { try { } catch (E e) { E b = new E(a); throw new F(b); } } }
class XZ35 { void m(int a) { try { } catch (E e) { int b = x.a; throw new E(b); } } }
class XZ36 { void m(int a) { try { } catch (E e) { int b[] = { a }; throw new E(b); } } }
class XZ37 { void m(int a) { try { } catch (E e) { int b = a; int c = 1; throw new E(c); } } }
class XZ38 { void m(int a) { try { } catch (E e) { final var b = a; throw new E(b.x()); } } }
