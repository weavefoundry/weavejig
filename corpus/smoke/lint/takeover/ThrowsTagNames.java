package com.example.smoke.lint.takeover;

import java.io.IOException;

/** C. */
class ThrowsTagNames {
  /**
   * M.
   * @throws IOException: x
   */
  void a() throws IOException {}
  /**
   * M.
   * @throws IOException, x
   */
  void b() throws IOException {}
  /**
   * M.
   * @throws java.io.IOException. x
   */
  void c() throws IOException {}
  /**
   * M.
   * @throws IOException- x
   */
  void d() throws IOException {}
  /**
   * M.
   * @throws IOExceptions x
   */
  void e() throws IOException {}
  /**
   * M.
   * @throws IOException
   */
  void f() throws IOException {}
}
