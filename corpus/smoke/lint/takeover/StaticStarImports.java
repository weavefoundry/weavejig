package com.example.smoke.lint.takeover;

import static org.junit.jupiter.api.Assertions.*;
import static org.junit.jupiter.api.Assertions.assertEquals;
import org.junit.jupiter.api.Assertions;
import org.junit.jupiter.api.Assertions.Inner;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.Inner.*;

class StaticStarImports extends Base {
  @Override public void a(int X) {}
  @Deprecated @Override public void b(int X) {}
  public @Override void c(int X) {}
  @java.lang.Override void d(int X) {}
  @Override @Deprecated void e(int X) {}
  @Deprecated // c
  @Override
  public void f(int X) {}
  /** Doc. */
  @Override
  public void g(int X) {}
  public void h(@Deprecated int X) {}
  void i(int X) {}
  // c
  @Override void j(int X) {}
  @SuppressWarnings("x") @Override void k(int X) {}
}
