import java.io.*;
import java.util.*;
class ResourcesReturned { InputStream fld; Rs rf; int n;
 static class Rs implements Closeable { int f; Rs g; public void close() { } int q() { return 1; } Rs self() { return this; } }
 Object a0() { Rs r = open(); return r.q(); }
 Object a1() { Rs r = open(); return r.f; }
 Object a2() { Rs r = open(); return r.g; }
 Object a3() { Rs r = open(); return r == null; }
 Object a4() { Rs r = open(); return r != null && n == 1; }
 Object a5() { Rs r = open(); return r == null ? 1 : 2; }
 Object a6() { Rs r = open(); return r == null ? null : r; }
 Object a7() { Rs r = open(); return r == null ? 1 : r.q(); }
 Object a8() { Rs r = open(); return foo(r); }
 Object a9() { Rs r = open(); return foo(r.f); }
 Object a10() { Rs r = open(); return foo(r.q()); }
 Object a11() { Rs r = open(); return foo(r).bar(); }
 Object a12() { Rs r = open(); return r.self().q(); }
 Object a13() { Rs r = open(); return r.self().f; }
 Object a14() { Rs r = open(); return (Object) r; }
 Object a15() { Rs r = open(); return ((Rs) r).f; }
 Object a16() { Rs r = open(); return ((Rs) r).q(); }
 Object a17() { Rs r = open(); return new Object[] { r }; }
 Object a18() { Rs r = open(); return new Foo(r); }
 Object a19() { Rs r = open(); return new Foo(r.f); }
 Object a20() { Rs r = open(); return new Foo(r) { }; }
 Object a21() { Rs r = open(); return () -> r; }
 Object a22() { Rs r = open(); return () -> r.q(); }
 Object a23() { Rs r = open(); return r.q() + 1; }
 Object a24() { Rs r = open(); return -r.f; }
 Object a25() { Rs r = open(); return !r.q(); }
 Object a26() { Rs r = open(); return r instanceof Rs; }
 Object a27() { Rs r = open(); return r.q(r); }
 Object a28() { Rs r = open(); return this.foo(r); }
 Object a29() { Rs r = open(); return foo(1, r == null); }
 Object a30() { Rs r = open(); return (r); }
 Object a31() { Rs r = open(); return (r.f); }
 Object a32() { Rs r = open(); return (r.q()); }
 Object a33() { Rs r = open(); return n + r.f; }
 Object a34() { Rs r = open(); return Objects.equals(r, null); }
 Object a35() { Rs r = open(); return n = r.f; }
 Object a36() { Rs r = open(); return x.y(r.f, this); }
 Object a37() { Rs r = open(); return switch (n) { case 1 -> r; default -> null; }; }
 Object a38() { Rs r = open(); return r::q; }
 Object a39() { Rs r = open(); return foo(r::q); }
 Object a40() { Rs r = open(); return r.g.f; }
 Object a41() { Rs r = open(); return r.g.q(); }
 Object a42() { Rs r = open(); return r != null && r.self().q(n); }
 Object a43() { Rs r = open(); return List.of(r); }
 Object a44() { Rs r = open(); return arr[r.f]; }
 Object a45() { Rs r = open(); return 1; }
 void b0() { Rs r = open(); try { if (r == null) { r = open(); } r.close(); } finally { r.close(); } }
 Object c0() { Rs r = open(); if (r == null) { r = open(); } r.close(); return r; }
 void b1() { Rs r = open(); try { if (r == null) r = open(); } finally { r.close(); } }
 Object c1() { Rs r = open(); if (r == null) r = open(); return r; }
 void b2() { Rs r = open(); try { if (null == r) { n++; r = open(); } } finally { r.close(); } }
 Object c2() { Rs r = open(); if (null == r) { n++; r = open(); } return r; }
 void b3() { Rs r = open(); try { if (r == null && n == 1) { r = open(); } } finally { r.close(); } }
 Object c3() { Rs r = open(); if (r == null && n == 1) { r = open(); } return r; }
 void b4() { Rs r = open(); try { if (r != null) { r = open(); } } finally { r.close(); } }
 Object c4() { Rs r = open(); if (r != null) { r = open(); } return r; }
 void b5() { Rs r = open(); try { if (r == null) { } else { r = open(); } } finally { r.close(); } }
 Object c5() { Rs r = open(); if (r == null) { } else { r = open(); } return r; }
 void b6() { Rs r = open(); try { if (n == 1) { r = open(); } } finally { r.close(); } }
 Object c6() { Rs r = open(); if (n == 1) { r = open(); } return r; }
 void b7() { Rs r = open(); try { while (r == null) { r = open(); } } finally { r.close(); } }
 Object c7() { Rs r = open(); while (r == null) { r = open(); } return r; }
 void b8() { Rs r = open(); try { if (r == null) { while (n > 1) { r = open(); } } } finally { r.close(); } }
 Object c8() { Rs r = open(); if (r == null) { while (n > 1) { r = open(); } } return r; }
 void b9() { Rs r = open(); try { if (r == null || n == 1) { r = open(); } } finally { r.close(); } }
 Object c9() { Rs r = open(); if (r == null || n == 1) { r = open(); } return r; }
 void b10() { Rs r = open(); try { if (r == null) { r = open(); r = open(); } } finally { r.close(); } }
 Object c10() { Rs r = open(); if (r == null) { r = open(); r = open(); } return r; }
 void b11() { Rs r = open(); try { if (r == null) { r = open(); } r = open(); } finally { r.close(); } }
 Object c11() { Rs r = open(); if (r == null) { r = open(); } r = open(); return r; }
 void b12() { Rs r = open(); try { r = r == null ? open() : r; } finally { r.close(); } }
 Object c12() { Rs r = open(); r = r == null ? open() : r; return r; }
 void b13() { Rs r = rf; try { r = open(); } finally { r.close(); } }
 Object c13() { Rs r = rf; r = open(); return r; }
 void b14() { Rs r = open(); try { if (r != rf) { r = open(); } } finally { r.close(); } }
 Object c14() { Rs r = open(); if (r != rf) { r = open(); } return r; }
 void b15() { Rs r = open(); try { if (rf == null) { r = open(); } } finally { r.close(); } }
 Object c15() { Rs r = open(); if (rf == null) { r = open(); } return r; }
 void b16() { Rs r = open(); try { if (Objects.isNull(r)) { r = open(); } } finally { r.close(); } }
 Object c16() { Rs r = open(); if (Objects.isNull(r)) { r = open(); } return r; }
 void b17() { Rs r = open(); try { try { n++; } catch (Exception e) { r = open(); } } finally { r.close(); } }
 Object c17() { Rs r = open(); try { n++; } catch (Exception e) { r = open(); } return r; }
 static Rs open() { return null; }
}
