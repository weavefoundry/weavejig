package a.b;
import a.*;
class AnnotatedKnownNames { @Override public int a; @Foo2 public int f;
@Foo public int b;
@Qux public int c;
@X.In public int d;
@b.Foo public int e;
@java.lang.Override public int g;
}
