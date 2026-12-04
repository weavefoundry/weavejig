package com.example.smoke.lint.checks;

public class Regexps {
  // System.out.println in a line comment
  /* System.out.println in a block comment */
  void m() {
    System.out.println("a"); // trailing System.out.println
    System.out.println("b"); /* c */ System.out.println("d");
    /* x */ System.out.println("e");
    String s = "System.out.println"; int FOO; int foo;   
    /*
     * System.out.println
     */
    if (true) { /* why */ } else { } while (true) {
      // why
    }
    for (;;) {   } try { /**/ } finally {}
    synchronized (this) { ; }
  }
}
