import java.util.*;
import org.x.*;
class Diamonds3<T> {
  static final TypeAd<Class> A = new TypeAd<Class>() { };
  TypeAd<String> b = new TypeAd<String>("x");
  TypeAd<String> b2 = new TypeAd<String>("x") { };
  TypeAd<Class> c() { return new TypeAd<Class>() { }; }
  Iterator<T> d() { return new AbstractIterator<T>() { }; }
  Iterator<T> d2() { return new AbstractIterator<T>(); }
  Object e() { return new AbstractIterator<T>() { }; }
  Object e2() { return new AbstractIterator<T>(); }
  void f() { g(new AbstractIterator<T>() { }); g(new AbstractIterator<T>()); h(new AbstractIterator<T>()); x.y(new AbstractIterator<T>()); h(new AbstractIterator<T>() { }); }
  void g(Object o) { } void h(Iterator<T> i) { }
  Unk u = new AbstractIterator<T>();
  Unk u2 = new AbstractIterator<T>() { };
  Unk<T> u3 = new Other<T, String>() { };
  Unk<T> u4 = new Other<T, String>();
  Unk<String> u5 = new AbstractIterator<T>();
  Unk<String> u6 = new AbstractIterator<T>() { };
  Unk<? extends T> u7 = new AbstractIterator<T>() { };
  Unk<? extends T> u8 = new AbstractIterator<T>();
  Unk<T> u9 = new AbstractIterator();
  Unk<T> v1 = new Unk();
  Unk<T> v2 = new Unk() { };
  TypeAd<Class<T>> v3 = new TypeAd<Class<T>>() { };
  Diamonds3() { v2 = new Unk<T>() { }; v2 = new Unk<T>(); }
  public int isX; boolean isIsX() { return true; } 
}
