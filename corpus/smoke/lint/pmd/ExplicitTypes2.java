import java.util.*;
class ExplicitTypes2 {
  void m(Object o, List<String> ls, Map<String, List<Integer>> m, String[] sa, Integer[][] ia, List<String>[] la, Map.Entry<String, Integer> e, java.sql.Date dd, Unknown u, Map<Unknown, String> mu) {
    var a = ls;
    var b = m;
    var c = sa;
    var d = ia;
    var x = la;
    var f = e;
    var g = dd;
    var h = u;
    var i = mu;
    var j = u.x();
    var k = u.x("a very very long string literal in here");
    var l = o;
    var n = ls.get(0);
    var p = 1;
    var q = new Unknown();
    var r = new Unknown[0];
    var s = new Unknown<String, String>();
    var t = new HashMap<>();
    var v = new org.x.Unknown();
    for (var w : ls) { }
    for (var y : m.entrySet()) { }
    var z = new HashMap<String, Integer>(m);
  }
}
