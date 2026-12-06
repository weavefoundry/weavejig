package com.example.smoke.lint.takeover;

class SuppressWarningsFormats {
  @SuppressWarnings("serial") int a;
  @SuppressWarnings("serialX") int b;
  @SuppressWarnings("unserial") int c;
  @SuppressWarnings("DangerousJavaDeserialization") int d;
  @SuppressWarnings({"x", "serial"}) int e;
  @SuppressWarnings(" serial ") int f;
  @SuppressWarnings("SERIAL") int g;
  @SuppressWarnings(value = "serial") int h;
  @SuppressWarnings("ser" + "ial") int i;
}
