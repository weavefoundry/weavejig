package com.example.smoke.lint.pmd;

import java.io.InputStream;

class EmptyTryWithResources {
  void f(InputStream in0) throws Exception {
    try (InputStream in = null) { }
    try (InputStream in = null; InputStream in2 = in) { }
    try (InputStream in = null; InputStream in2 = in;) { }
    try (InputStream in = null;) { }
    try (in0) { }
    try (in0; InputStream in2 = null) { }
    try (InputStream ignored = null) { }
    try (InputStream in = null; InputStream ignored = null) { }
    try (InputStream in = null) { } finally { }
    try (InputStream in = null; InputStream in2 = in) { } catch (Exception e) { }
    try (InputStream in = null; InputStream in2 = in) { /* c */ }
    try (InputStream in = null; InputStream in2 = in; InputStream in3 = in) { }
    try { } finally { }
  }
}

class EmptyTryWithResources2 {
  void f(InputStream in0) throws Exception {
    try (InputStream a = null; InputStream b = null; InputStream c = b) { }
    try (InputStream ignored = null; InputStream c = ignored) { }
    try (in0; InputStream b = null; InputStream c = b) { }
    try (InputStream b = null; InputStream c = b; in0) { }
    try (InputStream a = null; InputStream b = null) { }
    try (InputStream unused = null; InputStream ignored = null) { }
    try (InputStream b = in0) { }
    try (InputStream b = in0; InputStream c = in0) { }
    try (InputStream b = null; InputStream c = g(b)) { }
    try (this.x) { }
    try (InputStream a = null; InputStream ignored = a) { }
  }
  InputStream x;
  InputStream g(InputStream i) { return i; }
}
