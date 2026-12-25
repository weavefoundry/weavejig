package com.example.smoke.lint.checkstyle;
/** doc → x ✅ two
 *  → again {@code →}
 */
public class IllegalSymbols {
  // → c
  /* → */
  int a = 1; // → a → b
  String s = "→";
  char c = '→';
  String t = """
    → →
    """;
  int é; int 名;
  // 😀 🚀 🜀 😀
  // 𠀀 ‑ „
  String u = "\u2192";
  // \u2192
  int α; String v = "é→é";
}
