package a;
import java.util.*;
import org.x.Foreign;
class Enumerations implements Enumeration<String> { public boolean hasMoreElements() { return true; } public String nextElement() { return ""; } }
class Enm2 implements java.util.Enumeration { }
class Enm3 implements Runnable, Enumeration<Object> { }
class Enm4 { Object o = new Enumeration<String>() { }; Enumeration<String> e; Enumeration<String> f() { return null; } void g(Enumeration<String> x) { Enumeration<String> y = x; } }
interface Enm5 extends Enumeration<String> { }
class Enm6 implements Enm5 { }
class Enm7 extends Enumerations { }
class Enm8 { void m() { class L implements Enumeration<String> { } } static class N implements Enumeration<String> { } }
enum Enm9 implements Enumeration<String> { A }
record Enm10(int x) implements Enumeration<String> { }
class Enm11 extends StringTokenizer { }
class Enm12 implements @Deprecated Enumeration<String> { }
class Enm13 implements Foreign.Enumeration<String> { }
abstract class Enm14 implements Iterator<String>, Enumeration<String> { }
