package com.example.smoke.lint.checkstyle;
public class SwitchLoopElses {
  int sw(Object o, int k, boolean q) {
    switch (k) { case 1: while (true) { if (q) { break; } else { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { return 1; } else { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else { throw x; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { if (p) break; else return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else { foo(); return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); if (q) { foo(); } else { break; } } case 2: foo(); }
  }
}
