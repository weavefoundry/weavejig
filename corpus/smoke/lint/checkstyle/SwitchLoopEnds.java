package com.example.smoke.lint.checkstyle;
public class SwitchLoopEnds {
  int sw(Object o, int k, boolean q) {
    switch (k) { case 1: while (true) { if (q) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) break; } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); if (q) break; } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); if (q) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { foo(); if (q) { foo(); break; } } case 2: foo(); }
    switch (k) { case 1: do if (q) break; while (true); case 2: foo(); }
    switch (k) { case 1: do { if (q) break; } while (true); case 2: foo(); }
    switch (k) { case 1: do { if (q) break; foo(); } while (true); case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else { foo(); } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { foo(); } else { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { break; } catch (X e) { foo(); } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); } catch (X e) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { foo(); } finally { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { synchronized (o) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { while (q) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { switch (k) { case 1: break; } } case 2: foo(); }
    switch (k) { case 1: y: while (true) { while (q) { break y; } } case 2: foo(); }
    switch (k) { case 1: while (true) { z: { break z; } } case 2: foo(); }
    switch (k) { case 1: while (true) { break; foo(); } case 2: foo(); }
    switch (k) { case 1: while (true) break; case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { return 1; } if (p) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { if (p) { break; } } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { if (p) { break; } foo(); } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } foo(); if (p) { return 1; } } case 2: foo(); }
    switch (k) { case 1: while (true) { try { if (q) { break; } } catch (X e) { foo(); } } case 2: foo(); }
    switch (k) { case 1: for (;;) { if (q) { break; } } case 2: foo(); }
    switch (k) { case 1: while (true) { if (q) { break; } else if (p) { return 1; } } case 2: foo(); }
  }
}
