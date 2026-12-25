package com.example.smoke.lint.checkstyle;
class ThrowContextHidden { void m(int a) { { int b; } try { } catch (E e) { int b = 1; throw new E(b); } } }
class XY1 { void m(int a) { { int b; } try { } catch (E e) { if (x) { int b = 1; } throw new E(b); } } }
class XY2 { void m(int a) { { int b; } try { } catch (E e) { throw new E(b); } } }
class XY3 { int b; void m(int a) { try { } catch (E e) { int b = 1; throw new E(b); } } }
class XY4 { int e; void m(int a) { try { } catch (E e) { throw new E(e); } } }
class XY5 { void m(int a) { { int e; } try { } catch (E e) { throw new E(e); } } }
class XY6 { int e; void m() { try { } catch (E e) { throw new E(); } } }
class XY7 { void m() { { int e; } try { } catch (E e) { throw new E(); } } }
class XY8 { void m() { { int b; } try { } catch (E e) { int b; throw new E(); } } }
class XY9 { int b; void m() { try { } catch (E e) { int b; throw new E(); } } }
class XY10 { void m(int a) { { int b; } try { } catch (E e) { foo(b -> 1); throw new E(b); } } }
class XY11 { void m(int a) { { int b; } try { } catch (E e) { try { } catch (F b) { } throw new E(b); } } }
class XY12 { void m(int a) { { int b; } try { } catch (E e) { new Foo() { void x(int b) { } }; throw new E(b); } } }
class XY13 { void m(int a) { { int b; } try { } catch (E e) { for (int b : c) { } throw new E(b); } } }
class XY14 { void m(int a) { { int b; } try { } catch (E e) { if (x instanceof Foo b) { } throw new E(b); } } }
class XY15 { void m(int a) { { int b; } try { } catch (E e) { class L { int b; } throw new E(b); } } }
class XY16 { void m(int a) { { int f; } try { } catch (E e) { try { } catch (F f) { throw new E(f); } } } }
class XY17 { void m(int a) { { int e; } try { } catch (E e) { try { } catch (F f) { throw new E(e); } } } }
class XY18 { void m(int a) { { int b; } try { } catch (E e) { try { } catch (F f) { int b; throw new E(b); } } } }
class XY19 { void m(int a) { foo(e -> { try { } catch (E e) { throw new E(e); } }); } }
class XY20 { void m(int a) { { int e; } try { } catch (E e) { int b = foo(e); throw new E(b); } } }
class XY21 { int e; void m(int a) { try { } catch (E e) { int b = foo(e); throw new E(b); } } }
class XY22 { void m(int a) { foo(() -> { int b; try { } catch (E e) { int b; throw new E(b); } }); } }
class XY23 { void m(int a) { foo(b -> { try { } catch (E e) { int b; throw new E(b); } }); } }
class XY24 { int e; class T { void m(int a) { try { } catch (E e) { throw new E(e); } } } }
