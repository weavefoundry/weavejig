package a;
import java.util.*;
class ExplicitTypes {
  void m(Object o) throws Exception {
    var a = 1;
    var b = "x";
    var c = null;
    var d = -1;
    var e = (1);
    var f = true;
    var g = new ExplicitTypes();
    var h = new ExplicitTypes() { };
    var i = (new ExplicitTypes());
    var j = new int[1];
    var k = new int[] { 1 };
    var l = (Integer) o;
    var m = ((Integer) o);
    var n = foo();
    final var p = 1;
    @Deprecated var q = 1;
    for (var r = 0; r < 1; r++) { }
    for (var r = foo(); ; ) { }
    for (var s : list) { }
    for (final var s : list) { }
    for (int s : list) { }
    try (var t = foo()) { }
    try (var t = new Foo()) { }
    java.util.function.Function<String, String> u = (var x) -> x;
    if (o instanceof R(var x, var y)) { }
    switch (o) { case R(var x, var y) -> { } default -> { } }
    var v = """
      """;
    var w = ExplicitTypes.class;
    var x = 'c';
    var y = 1 + 1;
    var z = new ArrayList<Map<String, List<Integer>>>();
    var a1 = map.entrySet();
    var a2 = new HashMap<String, String>().entrySet();
    var a3 = (long) 1;
    var a4 = "a" + "b";
    var a5 = () -> 1;
    var a6 = Color.RED;
    var a7 = 1.5;
    Object a8 = 1;
    var a9 = outer.new Inner();
    var b1 = new HashMap<String, String>();
    var b2 = b1.entrySet();
    var b3 = b1.get("");
    var b4 = List.of("");
    var b5 = new int[0].length;
    var b6 = new String[] { "" };
    var b7 = b1.keySet();
    var b8 = b1.values().stream().toList();
    var b9 = new StringBuilder().append(1);
    var c1 = o.getClass();
    var c2 = new String[1][2];
    for (var c3 : b1.entrySet()) { }
    var c4 = b1.entrySet().iterator();
    var c5 = Long.valueOf(1);
    var c6 = Thread.currentThread().getUncaughtExceptionHandler();
  }
}
