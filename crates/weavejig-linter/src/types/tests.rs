//! What the types of expressions come out as.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, parse};

use super::Types;

/// The types of the arguments of the calls of `t(…)` in `body`, which stands
/// in a method of a class with some fields and nested types.
fn types(body: &str) -> Vec<String> {
    let text = format!(
        "\
package p;
import static java.util.stream.Collectors.toList;
import java.io.*;
import java.util.*;
import java.util.function.*;
import java.util.stream.Collectors;
import org.other.Foreign;

class Outer<T extends Number> extends AbstractList<T> {{
  List<String> names;
  static final Map<Integer, Shade[]> SHADES = null;
  int count;
  T value;
  enum Shade {{ DARK, LIGHT; Shade next() {{ return this; }} }}
  record Point(int x, List<Shade> shades) {{}}
  interface Named {{ String NAME = \"\"; String name(); }}
  static class Inner implements Named {{ public String name() {{ return NAME; }} }}
  <E> E pick(E a, E b) {{ return a; }}
  static <K, V extends Comparable<V>> Map<K, V> map(K key, V value) {{ return null; }}
  long over(long a) {{ return a; }}
  int over(int a) {{ return a; }}
  Object over(Object a) {{ return a; }}
  void m(Foreign foreign, List<? extends CharSequence> wild, List raw, Point point) {{
    {body}
  }}
}}
"
    );
    let parse = parse(&text);
    assert!(parse.is_ok(), "{:?}", parse.errors());
    let root = parse.syntax();
    let types = Types::new(&root);
    let is_t = |call: &SyntaxNode| {
        call.kind() == METHOD_CALL
            && crate::ast::call(call).is_some_and(|(name, _)| name.text() == "t")
    };
    root.descendants()
        .filter(is_t)
        .flat_map(|call| crate::ast::arguments(&crate::ast::call(&call).unwrap().1))
        .map(|arg| types.of(&arg).to_string())
        .collect()
}

#[test]
fn operators() {
    let body = "\
short s = 1; char c = 'c'; Integer boxed = 1; long l = 2; boolean b = true;
t(s + c, s + l, boxed * 2, 1f / 2, -s, ~c, +boxed, s << l, l >>> 1);
t(\"a\" + 1 + s, 1 + 2 + \"a\", s == c, !b, b & b, s & 1, s++, l += 1);
t(b ? 1 : boxed, b ? s : 1, b ? null : boxed, b ? boxed : \"\", b ? 1 : 2L);
t((Object) c, (int) 'c', new int[2][], new int[2][3][], int[].class, null, 0x10L);
";
    assert_eq!(
        types(body),
        [
            "int",
            "long",
            "int",
            "float",
            "int",
            "int",
            "int",
            "int",
            "long",
            "String",
            "String",
            "boolean",
            "boolean",
            "boolean",
            "int",
            "short",
            "long",
            "int",
            "short",
            "Integer",
            "(unknown)",
            "long",
            "Object",
            "int",
            "int[][]",
            "int[][][]",
            "Class<int[]>",
            "null",
            "long"
        ]
    );
}

#[test]
fn members() {
    let body = "\
t(names, this.count, value, SHADES, NAME, Shade.DARK, Outer.SHADES.get(1)[0].next());
t(point.x(), point.shades().get(0), new Inner().name(), Inner.NAME, new Inner().NAME, names.size());
t(System.out, File.separator, java.util.Map.Entry.class, get(0), Outer.this.count, SHADES.get(1).length);
t(Shade.valueOf(\"\"), Shade.values(), Shade.DARK.name(), foreign, foreign.field, foreign.call(), new Foreign());
";
    assert_eq!(
        types(body),
        [
            "java.util.List<String>",
            "int",
            "T",
            "java.util.Map<Integer, p.Outer.Shade[]>",
            "(unknown)",
            "p.Outer.Shade",
            "p.Outer.Shade",
            "int",
            "p.Outer.Shade",
            "String",
            "String",
            "String",
            "int",
            "java.io.PrintStream",
            "String",
            "Class<java.util.Map.Entry>",
            "T",
            "int",
            "int",
            "p.Outer.Shade",
            "p.Outer.Shade[]",
            "String",
            "org.other.Foreign",
            "(unknown)",
            "(unknown)",
            "org.other.Foreign",
        ]
    );
}

#[test]
fn calls() {
    let body = "\
t(over('c'), over(1L), over(\"\"), pick(1, 2), pick(\"\", null), map(\"\", 1), Outer.<Long, Integer>map(1L, 1));
t(wild.get(0), raw.get(0), raw.iterator(), Arrays.asList(1, 2), Arrays.asList(new String[0]), List.of(\"\", \"\"));
t(Collections.emptyList(), Objects.requireNonNull(names), Optional.of(names).get(), names.getClass());
t(names.toArray(new String[0]), names.stream().map(n -> n.length()).findFirst().get());
t(names.stream().filter(n -> n.isEmpty()).map(String::length).collect(Collectors.toList()));
t(names.stream().collect(Collectors.groupingBy(n -> n.length(), toList())), names.stream().mapToInt(String::length).sum());
t(new ArrayList<>(names), new HashMap<String, Long>(), new Date().getTime(), Integer.valueOf(1).longValue());
";
    assert_eq!(
        types(body),
        [
            "int",
            "long",
            "Object",
            "Integer",
            "String",
            "java.util.Map<String, Integer>",
            "java.util.Map<Long, Integer>",
            "CharSequence",
            "Object",
            "java.util.Iterator",
            "java.util.List<Integer>",
            "java.util.List<String>",
            "java.util.List<String>",
            "java.util.List<?>",
            "java.util.List<String>",
            "java.util.List<String>",
            "Class<? extends java.util.List>",
            "String[]",
            "Integer",
            "java.util.List<Integer>",
            "java.util.Map<Integer, java.util.List<String>>",
            "int",
            "java.util.ArrayList<String>",
            "java.util.HashMap<String, Long>",
            "long",
            "long",
        ]
    );
}

#[test]
fn variables_without_a_type() {
    let body = "\
var list = new ArrayList<Shade>(); t(list);
for (var shade : list) { t(shade); }
for (var entry : SHADES.entrySet()) { t(entry, entry.getKey(), entry.getValue()); }
SHADES.forEach((k, v) -> t(k, v));
BiFunction<String, Long, Date> f = (a, b) -> { t(a, b); return null; };
names.sort((a, b) -> { t(a); return 0; });
Object o = list; if (o instanceof String s && s.isEmpty()) { t(s); }
if (o instanceof Point(var x, var y)) { t(x); }
try (var in = new FileInputStream(\"\")) { t(in, in.read()); }
new Object() { long field; void n() { t(field, this.field, hashCode()); } };
Function<String, Integer> g = n -> n.length(); t(g.apply(\"\"));
names.stream().map(n -> n.length()).map(n -> n + 1L).forEach(n -> t(n));
switch (o) { case Shade shade: t(shade); default: }
t(switch (count) { case 1 -> 2; default -> { yield 3L; } });
";
    assert_eq!(
        types(body),
        [
            "java.util.ArrayList<p.Outer.Shade>",
            "p.Outer.Shade",
            "java.util.Map.Entry<Integer, p.Outer.Shade[]>",
            "Integer",
            "p.Outer.Shade[]",
            "Integer",
            "p.Outer.Shade[]",
            "String",
            "Long",
            "String",
            "String",
            "(unknown)",
            "java.io.FileInputStream",
            "int",
            "long",
            "long",
            "int",
            "Integer",
            "Long",
            "p.Outer.Shade",
            "long",
        ]
    );
}

/// Asserts that every expression of a file has the same type whether the
/// first or the last is asked for first.
fn assert_any_order(name: &str, text: &str) {
    let root = parse(text).syntax();
    let exprs: Vec<SyntaxNode> = root
        .descendants()
        .filter(|node| {
            matches!(
                node.kind(),
                METHOD_CALL
                    | NEW_EXPR
                    | NAME_EXPR
                    | FIELD_ACCESS
                    | BINARY_EXPR
                    | CONDITIONAL_EXPR
                    | SWITCH_EXPR
                    | CAST_EXPR
                    | LAMBDA_EXPR
            )
        })
        .collect();
    let ask = |expr: &SyntaxNode, types: &Types| {
        let call = types.resolve(expr, true).map(|call| call.declared);
        format!("{:?} {call:?}", types.of(expr))
    };
    let forwards = Types::new(&root);
    let forwards: Vec<String> = exprs.iter().map(|expr| ask(expr, &forwards)).collect();
    let backwards = Types::new(&root);
    for (expr, first) in exprs.iter().zip(&forwards).rev() {
        assert_eq!(&ask(expr, &backwards), first, "{name}: {expr}");
    }
}

/// Rules ask for types in whatever order they come to them, so the answers
/// must not depend on what was asked before.
#[test]
fn types_do_not_depend_on_the_order_of_questions() {
    assert_any_order(
        "lambdas",
        "\
import java.util.*;
import java.util.stream.*;

class Tasks {
  record Task(long next, List<String> names) {}
  final PriorityQueue<Task> tasks = new PriorityQueue<>(Comparator.comparing(t -> t.next()));
  Map<Long, List<String>> m(List<Task> all) {
    var byName = all.stream().collect(Collectors.groupingBy(t -> t.names().get(0)));
    byName.forEach((name, some) -> some.forEach(t -> System.out.println(name + t.next())));
    return all.stream()
        .flatMap(t -> t.names().stream().map(name -> new AbstractMap.SimpleEntry<>(t.next(), name)))
        .collect(Collectors.toMap(e -> e.getKey(), e -> new ArrayList<>(List.of(e.getValue())), (a, b) -> a));
  }
}
",
    );
    let smoke = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/smoke");
    let mut dirs = vec![std::path::PathBuf::from(smoke)];
    let mut files = Vec::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "java")
            {
                files.push(path);
            }
        }
    }
    assert!(files.len() > 100);
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        assert_any_order(&file.display().to_string(), &text);
    }
}
