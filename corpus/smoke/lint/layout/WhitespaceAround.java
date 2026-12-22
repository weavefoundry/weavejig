package layout;

import java.util.*;
import static java.lang.Math.*;

@SuppressWarnings(value="x")
class WhitespaceAround<T extends Comparable<T>&Runnable> {
  int a=1, b =2, c= 3;
  int[] d={1, 2}, e = {1,2}, f = { };
  static{ a(); }
  static {}
  { }
  {}
  WhitespaceAround(){}
  WhitespaceAround(int x) {}
  WhitespaceAround(long x) { }
  void empty(){}
  void empty2() {}
  void empty3() { }
  void body(){ a=b+c; a +=b; a-= c; a*=2; a/=2; a%=2; a<<=1; a>>=1; a>>>=1; a&=1; a|=1; a^=1; }
  int ops(int x, int y) {
    boolean t = x==y||x!=y&&x<y|x>y^x<=y&x>=y;
    int s = x<<y>>y>>>y+x-y*x/y%x;
    int u = t?x:y;
    int v = t ? x: y;
    int w = t ?x :y;
    assert x>0:"m";
    assert x > 0 : "m";
    int n = -x + +y - -x;
    int m = x++ + ++y;
    x = y = 3;
    return(x);
  }
  void keywords(Object o) {
    if(a > 0){ a(); }else{ a(); }
    if (a > 0) { a(); } else if(b > 0) { a(); }
    while(a > 0){ a--; }
    do{ a++; }while(a < 0);
    do { a++; } while (a < 0);
    for(int i = 0; i < 3; i++){ }
    for (int i = 0; i < 3; i++) {}
    for (String s:new String[0]) { }
    for (String s : new String[0]) {}
    try{ a(); }catch(Exception ex){ }finally{ }
    try { a(); } catch (Exception ex) {} finally {}
    synchronized(this){ a(); }
    synchronized (this) {}
    switch(a){ case 1: break; default: }
    switch (a) {}
    switch (a) { case 1 : break; default : }
    switch (a) { case 1->a(); default->{} }
    int k = switch (a) { case 1 -> 2; default -> { yield 3; } };
    Runnable r = ()->{};
    Runnable r2 = () -> {};
    Runnable r3 = () -> { };
    Runnable r4 = ()->a();
    java.util.function.Function<Integer, Integer> f2 = p->p;
    while (a > 0) {}
    while (a > 0);
    do {} while (a > 0);
    return;
  }
  Object anon() {
    a(new Object() {});
    a(new Object() { });
    a(new Object() {{ a(); }});
    a(new Object() { { a(); } });
    a(new Object() {
      int z;}, 1);
    Object q = new Object() {}.toString();
    List<String> l = new ArrayList<String>() {{ add("x"); }};
    a(() -> { a(); });
    a(() -> { a(); }, 2);
    int[][] g = {{1}, {2}};
    int[][] h = { {1}, {2} };
    return new Object() {};
  }
  <U> void generic(Map<String,?super T> m, List<? extends U> l) { }
  void labels() { outer:for (;;) { break outer; } }
  void a(Object... o) {}
  int a() { return 0; }
  interface I {}
  interface J { }
  enum E {}
  enum F { A{}, B { }, C }
  @interface An {}
  record R() {}
  class C{}
  class D
  {}
  void wrapped() {
    int x = 1
        +2;
    int y = 1+
        2;
    boolean z = x == 1
        &&y == 2;
  }
  void when(Object o) {
    switch (o) {
      case Integer i when(i > 0) -> a();
      case String s when s.isEmpty() -> a();
      default -> a();
    }
  }
}
