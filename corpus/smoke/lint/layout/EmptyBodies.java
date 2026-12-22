package layout;

import java.util.function.*;

class EmptyBodies{}
class EB1 {}
class EB2{ }
class EB3{ /* c */ }
class EB4{
}
class EB5{
  // c
}
class EB6{ int a; }
interface EI{}
enum EE{}
enum EE2{ ; }
enum EE3{ A }
record ER(){}
record ER2(int a){}
record ER3(int a){ ER3{} }
record ER4(int a){ ER4{ } ER4(){ this(1); } }
@interface EA{}
class EmptyUses {
  EmptyUses(){}
  EmptyUses(int a){ }
  void m(){}
  void m2()
  {}
  void m3() throws Exception{}
  abstract static class Abs{ abstract void a(); }
  static{}
  {}
  static {}
  void body(int x, Object o) throws Exception {
    while (x > 0){}
    for (;;){}
    for (int i : new int[0]){}
    do{} while (x > 0);
    if (x > 0){} else{}
    if (x > 0){} else if (x < 0){} else{ }
    try{} catch (Exception e){} finally{}
    try (AutoCloseable c = null){}
    synchronized (o){}
    switch (x){}
    switch (x){ default: }
    int y = switch (x){ default -> 1; };
    Runnable r = () ->{}; Runnable r2 = ()->{}; Runnable r3 = () -> {};
    Consumer<String> c = s ->{}; BiConsumer<String, String> bc = (a, b) ->{ /* c */ };
    Object an = new Object(){}; Object an2 = new Object() {}; Object an3 = new Object(){ int f; };
    int[] arr = new int[]{}; int[] arr2 = {};
    switch (x) { case 1:{} case 2: {} default:{} }
    switch (x) { case 1 ->{} default ->{} }
    {}
    label:{}
    while (x > 0)
    {}
    if (x > 0)/* c */{}
    for (int i = 0; i < 1; i++){ /* c */ }
    while (x > 0){
    }
    while (x > 0){
      // c
    }
    try{ } finally{ }
    Runnable r4 = () ->{ }; Object an4 = new Object(){ }; Object an5 = new java.util.ArrayList<String>(){};
    if (x > 0)
{}
    do{ } while (x > 0); do{ x++; } while (x > 0);
  }
}
