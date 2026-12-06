package com.example.smoke.lint.takeover;

import java.io.IOException;

class UnusedCatchParameters {
  int e;
  void e() {}
  void m(UnusedCatchParameters obj) {
    try { m(obj); } catch (Exception e) { }
    try { m(obj); } catch (Exception e) { e.printStackTrace(); }
    try { m(obj); } catch (Exception e) { Runnable r = () -> System.out.println(e); }
    try { m(obj); } catch (Exception e) { int e2 = 1; }
    try { m(obj); } catch (IllegalStateException | IllegalArgumentException e) { }
    try { m(obj); } catch (final Exception e) { }
    try { m(obj); } catch (Exception e) { new Object() { void m() { e.toString(); } }; }
    try { m(obj); } catch (Exception e) { String s = "e"; this.e = 1; obj.e(); obj.e = 2; e(); }
    try { m(obj); } catch (Exception e) { try { m(obj); } catch (Exception e2) { e2 = e; } }
    try { m(obj); } catch (Exception e) { throw new RuntimeException(e); }
    try { m(obj); } catch (Exception e) { e = null; }
    try { m(obj); } catch (Exception ex) { e++; }
    try { m(obj); } catch (Exception e) { UnusedCatchParameters.this.e = 2; }
  }
}
