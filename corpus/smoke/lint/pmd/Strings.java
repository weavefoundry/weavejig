package lint.pmd;

import java.io.IOException;
import java.text.SimpleDateFormat;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;

// Probes for PMD's rules about strings and string builders. Each method is
// about one rule; the others fire here and there along the way.
public class Strings {
  static final String CONST = "constant";
  static final int SIZE = 2;
  static Object sink;
  private final StringBuilder field = new StringBuilder();
  private String name = "name";
  private Strings other;

  static void use(Object o) {
    sink = o;
  }

  StringBuilder make() {
    return new StringBuilder();
  }

  String helper() {
    return name;
  }

  String foo(String x) {
    return x;
  }

  // AppendCharacterWithChar
  void appendChar(StringBuilder sb, StringBuffer buf, String s, Appendable out) throws IOException {
    sb.append("a");
    sb.append("ab");
    sb.append("\n");
    sb.append("\\");
    sb.append("\u00e9");
    sb.append("\uD83D\uDE00");
    sb.append("\uu0041");
    sb.append("\101");
    sb.append("\7\7");
    sb.append("");
    buf.append("b");
    out.append("c");
    field.append("d");
    this.field.append("e");
    sb.append("x").append("y").append(s);
    sb.append("f" + s);
    sb.insert(0, "h");
    new StringBuilder().append("i");
    make().append("j");
    sb.append("k", 0, 1);
    var inferred = new StringBuilder();
    inferred.append("l");
    StringBuilder t = sb.append("m");
    use(s.concat("n"));
    use(t);
    sb.append(s)
        .append(
            "z")
        .append(s);
  }

  // ConsecutiveAppendsShouldReuse
  void consecutive(StringBuilder sb, String s) {
    sb.append("one");
    sb.append(s);
    sb.append("three").append(s);
    use(s);
    sb.append(s);
    StringBuilder local = new StringBuilder();
    local.append(s);
    local.append(s);
    StringBuilder chained = new StringBuilder().append(s);
    chained.append(s);
    StringBuffer buf = new StringBuffer("init");
    buf.append(s);
    sb.append(s);
    buf.append(s);
    sb.append(s);
    // a comment between
    sb.append(s);
    if (s != null) {
      sb.append(s);
    }
    sb.append(s);
    field.append(s);
    field.append(s);
    this.field.append(s);
    this.field.append(s);
    sb.insert(0, s);
    sb.append(s);
    sb.append(s).toString();
    sb.append(s);
    String r = sb.append(s).toString();
    sb.append(s);
    use(sb.append(s).append(s).length());
    sb.reverse().append(s);
    sb.append(s);
    sb.append(s).reverse();
    sb.append(s);
    sb.append(s);
    {
      sb.append(s);
    }
    sb.append(s);
    ;
    sb.append(s);
    sb.append(s, 0, 1);
    sb.append(s);
    StringBuilder u;
    u = new StringBuilder().append(s);
    u.append(s);
    StringBuilder v = sb.append(s);
    v.append(s);
    StringBuilder w = make().append(s);
    w.append(s);
    if (r.isEmpty()) sb.append(s);
    else sb.append(r);
    switch (r) {
      case "a":
        sb.append(s);
        sb.append(r);
        break;
      default:
        sb.append(s);
    }
  }

  // ConsecutiveLiteralAppends
  void literals(StringBuilder sb, String s, int i, String[] arr) {
    sb.append("Hello").append(" ").append("World");
    sb.append(s);
    sb.append('h').append('e');
    sb.append(s);
    sb.append(1).append('m');
    sb.append(s);
    sb.append("single");
    sb.append(s);
    sb.append("a" + "b").append("c");
    sb.append(s);
    sb.append("one");
    use(s);
    sb.append("two");
    sb.append(s);
    sb.append("one");
    if (i > 0) {
      sb.append("two");
    }
    sb.append(s);
    sb.append("one");
    if (i > 0) {
      use(s);
    }
    sb.append("two");
    sb.append(s);
    sb.append("one");
    sb.toString();
    sb.append("two");
    sb.append(s);
    sb.append("one").append(s).append("two").append("three");
    sb.append(s);
    sb.append(1.5).append(true).append(2L);
    sb.append(s);
    sb.append("x").append(i).append("y");
    sb.append(s);
    sb.append(CONST).append("y");
    sb.append(s);
    sb.append("x");
    for (int k = 0; k < 3; k++) {
      sb.append("y");
      sb.append("z");
    }
    sb.append("w");
    sb.append(s);
    sb.append("one");
    {
      sb.append("two");
    }
    sb.append(s);
    sb.append("one");
    try {
      sb.append("two");
    } finally {
      sb.append("three");
    }
    sb.append(s);
    if (i > 0) {
      sb.append("a");
      sb.append("b");
    } else {
      sb.append("c");
      sb.append("d");
    }
    sb.append(s);
    switch (i) {
      case 1:
        sb.append("a");
        sb.append("b");
        break;
      case 2:
        sb.append("c");
      default:
        sb.append("d");
    }
    sb.append(s);
    sb.append("a");
    synchronized (this) {
      sb.append("b");
    }
    sb.append(s);
    sb.append("a");
    Runnable run = () -> sb.append("b");
    sb.append("c");
    sb.append(s);
    sb.append("a");
    use(sb);
    sb.append("b");
    sb.append(s);
    sb.append("a");
    sb.append(s + "x");
    sb.append("b");
    sb.append(-1).append("c");
    sb.append(s);
    sb.append("a").append("b" + s).append("c").append("d");
    sb.append(s);
    sb.append("a").insert(0, "b").append("c");
    sb.append(s);
    sb.append("a").append(foo("x")).append("c");
    sb.append(s);
    sb.append("a").append(i + 1).append("c");
    sb.append(s);
    sb.append("a").append(s + s).append("c");
    sb.append(s);
    sb.append("a").append(1 + 2).append("c");
    sb.append(s);
    sb.append("a").append(CONST + "x").append("c");
    sb.append(s);
    sb.append("a").append(arr[0]).append("c");
    sb.append(s);
    sb.append("a").append(s + 1).append("c");
    sb.append(s);
    sb.append("a").append(i + "b").append("c");
    sb.append(s);
    sb.append("a").append("b", 0, 1).append(s);
    sb.append("a").append(s, 0, 1).append("c");
    sb.append(s);
    sb.append("a")
        .append(s)
        .append("b")
        .append("c");
    use(run);
  }

  void literalsDeclared(String s, StringBuilder p) {
    StringBuilder a = new StringBuilder("init");
    a.append("lit");
    StringBuilder b = new StringBuilder();
    b.append("lit");
    StringBuilder c = new StringBuilder().append("x").append("y");
    StringBuilder d = new StringBuilder("init").append("y");
    d.append(s);
    StringBuffer e = new StringBuffer();
    e.append("x");
    e.append("y");
    e.append("z");
    StringBuilder f = new StringBuilder(16);
    f.append("x");
    f.append("y");
    field.append("a");
    field.append("b");
    this.field.append("c");
    p.append("a").append("b");
    use(a.toString() + b + c + d + e + f);
  }

  // StringInstantiation
  void instantiation(String s, char[] chars, byte[] bytes, StringBuilder sb) {
    use(new String("lit"));
    use(new String(s));
    use(new String());
    use(new String(chars));
    use(new String(bytes));
    use(new String(chars, 0, 1));
    use(new String(sb));
    use(new String(s + "x"));
    use(new String(s.trim()));
    use(new java.lang.String("q"));
    use(new String(name));
    use(new String(this.name));
    use(
        new String(
            "lit"));
  }

  // SimpleDateFormatNeedsLocale
  void dates() {
    use(new SimpleDateFormat("p"));
    use(new SimpleDateFormat("p", Locale.US));
    use(new SimpleDateFormat());
    use(new java.text.SimpleDateFormat("p"));
  }

  // UseEqualsToCompareStrings
  boolean equalsCompare(String s, String t, Object o) {
    use(s == "one");
    use("one" == s);
    use(s != t);
    use(s == null);
    use(o == "x");
    use(o == s);
    use(name == s);
    use(s.trim() == t);
    use(s == other.name);
    use(helper() == t);
    boolean b = s
        == name;
    return "a" == "b" || b;
  }

  // UseIndexOfChar
  void indexOf(String s, StringBuilder sb) {
    use(s.indexOf("d"));
    use(s.indexOf("dd"));
    use(s.indexOf('d'));
    use(s.lastIndexOf("e"));
    use(s.indexOf("f", 3));
    use(sb.indexOf("g"));
    use("lit".indexOf("h"));
    use(s.indexOf("\n"));
    use(name.indexOf("j"));
    use(s.trim().indexOf("k"));
    use(s.trim()
        .indexOf(
            "d"));
  }

  // UseStringBufferLength
  void length(StringBuilder sb, StringBuffer buf, String s, CharSequence cs, Object o, Integer i) {
    use(sb.toString().equals(""));
    use(sb.toString().length() == 0);
    use(buf.toString().length() > 3);
    use(sb.toString().isEmpty());
    use(s.toString().length() == 0);
    use(cs.toString().length() == 0);
    use("".equals(sb.toString()));
    use(sb.toString().length());
    use(sb.toString().equals("x"));
    use(sb.toString().trim().length() == 0);
    use(o.toString().length() == 0);
    use(i.toString().length() == 0);
    use(toString().length() == 0);
    use(o.toString().equals(""));
    use(s.toString().equals(""));
    use(cs.toString().equals(""));
    use(field.toString().length() == 0);
    use(sb.append(s).toString().length() == 0);
    use(sb.toString().equalsIgnoreCase(""));
    use(sb
        .toString()
        .length() == 0);
  }

  // StringToString
  String toStr(String s, Object o, List<String> list, Iterator<String> strings) {
    use("lit".toString());
    use(s.trim().toString());
    use(name.toString());
    use(this.name.toString());
    use(o.toString());
    use(list.get(0).toString());
    use(strings.next().toString());
    use((s + "x").toString());
    use(String.valueOf(1).toString());
    use(helper().toString());
    use(other.helper().toString());
    use(other.toString());
    use(list.toString());
    return s.toString();
  }

  // InefficientEmptyStringCheck
  boolean empty(String s, StringBuilder sb) {
    use(s.trim().length() == 0);
    use(s.trim().isEmpty());
    use(s.strip().isEmpty());
    use(s.trim().length() > 0);
    use(s.strip().isBlank());
    use(s.trim().length());
    use(s.trim().length() == 1);
    use(name.trim().length() != 0);
    use(helper().trim().length() == 0);
    use(0 == s.trim().length());
    use(s.trim().length() < 1);
    use(s.stripLeading().isEmpty());
    use(s.trim().isBlank());
    use(sb.toString().trim().length() == 0);
    use(s.isEmpty());
    use(s
        .trim()
        .length()
        == 0);
    return s.trim().length() == 0;
  }

  // UselessStringValueOf
  String valueOf(int i, Object o, String s, char c, char[] chars) {
    s = "a" + String.valueOf(i);
    s = String.valueOf(i) + "a";
    s = String.valueOf(i) + i;
    s = s + String.valueOf(o);
    s = "a" + String.valueOf(c) + "b";
    s = "a" + Integer.valueOf(i);
    s = String.valueOf(i);
    s += String.valueOf(i);
    s = name + String.valueOf(i);
    use(new StringBuilder().append(String.valueOf(i)));
    s = 1 + String.valueOf(i);
    s = "a" + java.lang.String.valueOf(i);
    s = "a" + String.valueOf(chars);
    s = s + s + String.valueOf(1);
    s = String.valueOf(1) + 2 + s;
    s = 1 + 2 + String.valueOf(1) + s;
    s = "a"
        + String
            .valueOf(1);
    return "r" + String.valueOf(i);
  }

  // InefficientStringBuffering
  void buffering(StringBuilder sb, String s, int i) {
    sb.append("a" + "b");
    use(i);
    sb.append("a" + s);
    use(i);
    sb.append(s + s);
    use(i);
    sb.append(i + 1);
    use(i);
    sb.append("a" + i);
    use(i);
    sb.append("a" + 1);
    use(i);
    sb.append("a" + CONST);
    use(i);
    sb.append(s + "a" + "b");
    use(new StringBuilder("a" + s));
    use(new StringBuffer(s + s));
    use(new StringBuilder("a" + "b"));
    use(new StringBuilder(i + 1));
    sb.append(foo("a" + s));
    use(i);
    sb.append(("a" + s).trim());
    use(i);
    sb.insert(0, "a" + s);
    use(i);
    sb.append(s.length() + i);
    use(i);
    sb.append("a" + s, 0, 1);
    use(i);
    sb.append("" + s);
    use(i);
    sb.append(
        "a"
            + s);
  }

  // UseStringBufferForStringAppends
  String appends(String s, List<String> list, String p) {
    String single = "";
    single += s;
    String result = "";
    result += s;
    for (String e : list) {
      result += e;
    }
    name += s;
    this.name += s;
    int n = 0;
    n += 1;
    n += 2;
    result = result + s;
    result = s + result;
    result = "a" + s;
    String looped = "";
    for (String e : list) {
      looped += e;
    }
    for (String e : list) {
      String inside = "";
      inside += e;
      use(inside);
    }
    String branched = "";
    if (n > 0) {
      branched += s;
    } else {
      branched += "x";
    }
    p += s;
    p += s;
    Object o = "";
    o = o + "x";
    o = o + "y";
    String[] box = {""};
    box[0] += s;
    box[0] += s;
    while (n < 3) {
      result = result + "a";
      n++;
    }
    result
        += s;
    use(branched + looped + single + o + p + box[0]);
    return result;
  }

  // InsufficientStringBufferDeclaration
  void insufficient(String s, int n, char c) {
    StringBuilder plain = new StringBuilder();
    plain.append("12345678901234567890");
    StringBuilder exact = new StringBuilder();
    exact.append("1234567890123456");
    StringBuilder seventeen = new StringBuilder();
    seventeen.append("12345678901234567");
    StringBuilder sized = new StringBuilder(5);
    sized.append("123456");
    StringBuilder sizedOk = new StringBuilder(6);
    sizedOk.append("123456");
    StringBuilder sizedExpr = new StringBuilder(2 + 3);
    sizedExpr.append("123456");
    StringBuilder sizedVar = new StringBuilder(n);
    sizedVar.append("12345678901234567890");
    StringBuilder sizedConst = new StringBuilder(SIZE);
    sizedConst.append("12345678901234567890");
    StringBuilder strCtor = new StringBuilder("abc");
    strCtor.append("12345678901234567890");
    StringBuilder strCtorOk = new StringBuilder("abc");
    strCtorOk.append("1234567890123456");
    StringBuilder strCtorVar = new StringBuilder(s);
    strCtorVar.append("12345678901234567890");
    StringBuilder chars = new StringBuilder(2);
    chars.append('a').append('b').append('c');
    StringBuilder ints = new StringBuilder(2);
    ints.append(12345);
    StringBuilder bools = new StringBuilder(2);
    bools.append(true);
    StringBuilder nonLit = new StringBuilder(2);
    nonLit.append(s).append(n).append(c);
    StringBuilder concat = new StringBuilder(2);
    concat.append("abcd" + s);
    StringBuilder constName = new StringBuilder(2);
    constName.append(CONST);
    StringBuilder threeArgs = new StringBuilder(2);
    threeArgs.append("abcdef", 0, 2);
    StringBuilder inserted = new StringBuilder(2);
    inserted.insert(0, "abcdef");
    StringBuilder escape = new StringBuilder(2);
    escape.append("\n\t\\");
    StringBuilder chainInit = new StringBuilder(2).append("abc");
    chainInit.append("d");
    StringBuffer buffer = new StringBuffer();
    buffer.append("12345678901234567890");
    StringBuilder made = make();
    made.append("12345678901234567890");
    var inferred = new StringBuilder(2);
    inferred.append("abc");
    StringBuilder multiline =
        new StringBuilder(
            2);
    multiline.append("abc");
    use(plain.toString() + exact + seventeen + sized + sizedOk + sizedExpr + sizedVar);
    use(sizedConst.toString() + strCtor + strCtorOk + strCtorVar + chars + ints + bools);
    use(nonLit.toString() + concat + constName + threeArgs + inserted + escape + chainInit);
    use(buffer.toString() + made + inferred + multiline);
  }

  void insufficientBranches(String s, int n) {
    StringBuilder ifElse = new StringBuilder(4);
    if (n > 0) {
      ifElse.append("abc");
    } else {
      ifElse.append("abcdefg");
    }
    StringBuilder ifOnly = new StringBuilder(2);
    if (n > 0) {
      ifOnly.append("abc");
    }
    StringBuilder ifElseIf = new StringBuilder(7);
    if (n > 0) {
      ifElseIf.append("abc");
    } else if (n < 0) {
      ifElseIf.append("abcdefg");
    } else {
      ifElseIf.append("a");
    }
    ifElseIf.append("z");
    StringBuilder nested = new StringBuilder(4);
    if (n > 0) {
      if (n > 1) {
        nested.append("abc");
      } else {
        nested.append("abcde");
      }
      nested.append("z");
    } else {
      nested.append("ab");
    }
    StringBuilder nestedOk = new StringBuilder(5);
    if (n > 0) {
      if (n > 1) {
        nestedOk.append("abc");
      } else {
        nestedOk.append("abcde");
      }
      nestedOk.append("z");
    } else {
      nestedOk.append("ab");
    }
    StringBuilder loop = new StringBuilder(2);
    for (int i = 0; i < 9; i++) {
      loop.append("abc");
    }
    StringBuilder loopOk = new StringBuilder(3);
    for (int i = 0; i < 9; i++) {
      loopOk.append("abc");
    }
    StringBuilder switched = new StringBuilder(6);
    switch (n) {
      case 1:
        switched.append("abc");
        break;
      case 2:
        switched.append("abcdefg");
        break;
      default:
        switched.append("a");
    }
    StringBuilder tried = new StringBuilder(10);
    try {
      tried.append("abc");
    } catch (RuntimeException e) {
      tried.append("abcdefg");
    } finally {
      tried.append("z");
    }
    StringBuilder ternary = new StringBuilder(6);
    ternary.append(n > 0 ? "abc" : "abcdefg");
    StringBuilder reassigned = new StringBuilder(2);
    reassigned.append("abc");
    reassigned = new StringBuilder(100);
    reassigned.append("abcdef");
    reassigned = new StringBuilder(3);
    reassigned.append("abcdef");
    StringBuilder reset = new StringBuilder(5);
    reset.append("abc");
    reset.setLength(0);
    reset.append("abcdef");
    StringBuilder ensured = new StringBuilder(2);
    ensured.ensureCapacity(100);
    ensured.append("abc");
    StringBuilder late;
    late = new StringBuilder(2);
    late.append("abc");
    use(ifElse.toString() + ifOnly + ifElseIf + nested + nestedOk + loop + loopOk + switched);
    use(tried.toString() + ternary + reassigned + reset + ensured + late + s);
  }
}
