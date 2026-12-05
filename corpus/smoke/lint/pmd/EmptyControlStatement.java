package pmd;

import java.io.*;
class EmptyControlStatement {
  static {}
  {}
  static {
    // comment
  }
  void m(boolean b, Iterable<?> it, InputStream in) throws Exception {
    if (b) {}
    if (b) {
      // comment
    }
    if (b) { b = !b; } else {}
    if (b) ;
    while (b) {}
    while (b) ;
    do {} while (b);
    do ; while (b);
    for (;;) {}
    for (Object unused : it) {}
    for (Object unused : it) {
      // nothing
    }
    for (Object o : it) {
      // nothing
    }
    for (Object ignored : it) {}
    for (Object o : it) {}
    for (Object o : it) ;
    switch (1) {}
    switch (1) { default: }
    synchronized (this) {}
    try {} finally { b = true; }
    try { b = false; } finally {}
    try (InputStream x = in) {}
    try (in) {}
    try (InputStream x = in) {
      // comment
    }
    {}
    {
      // comment
    }
    ;
    Runnable r = () -> {};
    if (b) {} else if (!b) {}
    if (b
        && !b) {}
    label: {}
  }
  void n() {}
  class Inner {}
}
