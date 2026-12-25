package a;
import java.util.concurrent.TimeUnit;
import org.x.Foreign;
class ExhaustiveSwitches {
  enum C { A, B; void z() { switch (this) { case A: break; case B: break; default: break; } } }
  enum Empty { }
  sealed interface S permits X, Y { } record X(int i) implements S { } record Y() implements S { }
  sealed interface S2 { } final class X2 implements S2 { } final class Y2 implements S2 { }
  sealed static abstract class S3 { } static final class X3 extends S3 { } static non-sealed class Y3 extends S3 { } static final class Z3 extends Y3 { }
  sealed static class S4 { } static final class X4 extends S4 { }
  void a(C c, S s, S2 s2, S3 s3, S4 s4, Foreign f, Object o, boolean b, TimeUnit u, Empty e, int n, X x) {
    switch (c) { case A: break; case B: break; default: break; }
    switch (c) { case A: break; default: break; }
    switch (c) { case A: break; default: break; case B: }
    switch (c) { case A, B: break; default: break; }
    switch (c) { case A: case B: default: break; }
    switch (c) { case A -> {} case B -> {} default -> {} }
    switch (c) { case A -> {} case B -> {} }
    n = switch (c) { case A -> 1; case B -> 2; default -> 3; };
    n = switch (c) { case A -> 1; default -> 3; };
    switch (c) { default: break; }
    switch (e) { default: break; }
    switch (c) { case null -> {} case A -> {} case B -> {} default -> {} }
    switch (c) { case A -> {} case B -> {} case null, default -> {} }
    switch (c) { case C.A -> {} case C.B -> {} default -> {} }
    switch (s) { case X q -> {} case Y q -> {} default -> {} }
    switch (s) { case X q -> {} default -> {} }
    switch (s) { case X q -> {} case Y q -> {} }
    switch (s) { case X(int i) -> {} case Y() -> {} default -> {} }
    switch (s) { case X(var i) -> {} case Y q -> {} default -> {} }
    switch (s) { case X q when b -> {} case Y q -> {} default -> {} }
    switch (s) { case S q -> {} default -> {} }
    switch (s2) { case X2 q -> {} case Y2 q -> {} default -> {} }
    switch (s3) { case X3 q -> {} case Y3 q -> {} default -> {} }
    switch (s3) { case X3 q -> {} case Z3 q -> {} default -> {} }
    switch (s4) { case X4 q -> {} default -> {} }
    switch (s4) { case X4 q -> {} case S4 q -> {} default -> {} }
    switch (f) { case A -> {} default -> {} }
    switch (f.c) { case A: break; default: break; }
    switch (o) { case String q -> {} default -> {} }
    switch (o) { case Object q -> {} default -> {} }
    switch (b) { case true -> {} case false -> {} default -> {} }
    switch (u) { case NANOSECONDS: case MICROSECONDS: case MILLISECONDS: case SECONDS: case MINUTES: case HOURS: case DAYS: break; default: }
    switch (u) { case NANOSECONDS: case MICROSECONDS: case MILLISECONDS: case SECONDS: case MINUTES: case HOURS: break; default: }
    switch (n) { case 1: break; default: }
    switch (x) { case X q -> {} default -> {} }
    switch (s) { case X _ -> {} case Y _ -> {} default -> {} }
    switch (s) { case X _, Y _ -> {} default -> {} }
    switch (c) { case A: break; case B: break; default: throw new IllegalStateException(); }
  }
}
