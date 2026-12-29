//! Tree-shape and error-recovery tests for the parser.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, parse};

/// Parses `body` as the statements of a method and returns the kinds of all
/// nodes inside the method's block, in preorder.
fn kinds_in_method(body: &str) -> Vec<SyntaxKind> {
    let text = format!("class C {{ void m() {{ {body} }} }}");
    let parse = parse(&text);
    assert!(
        parse.is_ok(),
        "{body}: {:?}\n{}",
        parse.errors(),
        parse.debug_tree()
    );
    let block = parse
        .syntax()
        .descendants()
        .find(|n| n.kind() == BLOCK)
        .unwrap();
    block.descendants().skip(1).map(|n| n.kind()).collect()
}

fn accepts(text: &str) {
    let parse = parse(text);
    assert!(
        parse.is_ok(),
        "{text}: {:?}\n{}",
        parse.errors(),
        parse.debug_tree()
    );
    assert_eq!(parse.syntax().text().to_string(), text);
}

fn rejects(text: &str) {
    let parse = parse(text);
    assert!(
        !parse.is_ok(),
        "{text} should not parse:\n{}",
        parse.debug_tree()
    );
    assert_eq!(parse.syntax().text().to_string(), text);
}

#[test]
fn declaration_or_expression() {
    assert_eq!(
        kinds_in_method("a = b;"),
        [EXPR_STMT, ASSIGN_EXPR, NAME_EXPR, NAME_EXPR]
    );
    assert_eq!(
        kinds_in_method("a b;"),
        [LOCAL_VAR_DECL, NAMED_TYPE, VARIABLE_DECLARATOR]
    );
    assert_eq!(
        kinds_in_method("a.b<c> d = e;"),
        [
            LOCAL_VAR_DECL,
            NAMED_TYPE,
            TYPE_ARGS,
            NAMED_TYPE,
            VARIABLE_DECLARATOR,
            NAME_EXPR
        ]
    );
    assert_eq!(
        kinds_in_method("a[i] = 1;"),
        [
            EXPR_STMT,
            ASSIGN_EXPR,
            ARRAY_ACCESS,
            NAME_EXPR,
            NAME_EXPR,
            LITERAL
        ]
    );
    assert_eq!(
        kinds_in_method("int[] a[];"),
        [
            LOCAL_VAR_DECL,
            ARRAY_TYPE,
            PRIMITIVE_TYPE,
            VARIABLE_DECLARATOR
        ]
    );
    assert_eq!(kinds_in_method("a(b < c);")[0], EXPR_STMT);
}

#[test]
fn generics_and_shifts() {
    assert_eq!(
        kinds_in_method("x = a >> b;"),
        [
            EXPR_STMT,
            ASSIGN_EXPR,
            NAME_EXPR,
            BINARY_EXPR,
            NAME_EXPR,
            NAME_EXPR
        ]
    );
    assert_eq!(
        kinds_in_method("x = a >>> b > c;"),
        [
            EXPR_STMT,
            ASSIGN_EXPR,
            NAME_EXPR,
            BINARY_EXPR,
            BINARY_EXPR,
            NAME_EXPR,
            NAME_EXPR,
            NAME_EXPR
        ]
    );
    assert_eq!(
        kinds_in_method("Map<K, List<V>> m;"),
        [
            LOCAL_VAR_DECL,
            NAMED_TYPE,
            TYPE_ARGS,
            NAMED_TYPE,
            NAMED_TYPE,
            TYPE_ARGS,
            NAMED_TYPE,
            VARIABLE_DECLARATOR
        ]
    );
    // `> >` with a space is not a shift.
    rejects("class C { int m() { return a > > b; } }");
}

#[test]
fn precedence() {
    // a + b * c  =>  a + (b * c)
    assert_eq!(
        kinds_in_method("x = a + b * c;")[3..],
        [BINARY_EXPR, NAME_EXPR, BINARY_EXPR, NAME_EXPR, NAME_EXPR]
    );
    // a * b + c  =>  (a * b) + c
    assert_eq!(
        kinds_in_method("x = a * b + c;")[3..],
        [BINARY_EXPR, BINARY_EXPR, NAME_EXPR, NAME_EXPR, NAME_EXPR]
    );
    // a - b - c  =>  (a - b) - c
    assert_eq!(
        kinds_in_method("x = a - b - c;")[3..],
        [BINARY_EXPR, BINARY_EXPR, NAME_EXPR, NAME_EXPR, NAME_EXPR]
    );
    // a = b = c  =>  a = (b = c)
    assert_eq!(
        kinds_in_method("a = b = c;"),
        [
            EXPR_STMT,
            ASSIGN_EXPR,
            NAME_EXPR,
            ASSIGN_EXPR,
            NAME_EXPR,
            NAME_EXPR
        ]
    );
}

#[test]
fn casts_lambdas_and_parens() {
    assert_eq!(
        kinds_in_method("x = (T) y;")[3..],
        [CAST_EXPR, NAMED_TYPE, NAME_EXPR]
    );
    assert_eq!(
        kinds_in_method("x = (int) -y;")[3..],
        [CAST_EXPR, PRIMITIVE_TYPE, PREFIX_EXPR, NAME_EXPR]
    );
    // `(a) - b` is a subtraction, not a cast of `-b`.
    assert_eq!(
        kinds_in_method("x = (a) - b;")[3..],
        [BINARY_EXPR, PAREN_EXPR, NAME_EXPR, NAME_EXPR]
    );
    assert_eq!(
        kinds_in_method("x = (a, b) -> a;")[3..],
        [LAMBDA_EXPR, LAMBDA_PARAMS, PARAM, PARAM, NAME_EXPR]
    );
    assert_eq!(
        kinds_in_method("x = a -> { };")[3..],
        [LAMBDA_EXPR, PARAM, BLOCK]
    );
    assert_eq!(
        kinds_in_method("x = (A & B) () -> 1;")[3..],
        [
            CAST_EXPR,
            INTERSECTION_TYPE,
            NAMED_TYPE,
            NAMED_TYPE,
            LAMBDA_EXPR,
            LAMBDA_PARAMS,
            LITERAL
        ]
    );
}

#[test]
fn calls_and_references() {
    assert_eq!(
        kinds_in_method("a.b(c).d();"),
        [
            EXPR_STMT,
            METHOD_CALL,
            METHOD_CALL,
            NAME_EXPR,
            ARG_LIST,
            NAME_EXPR,
            ARG_LIST
        ]
    );
    assert_eq!(
        kinds_in_method("x = List<String>::new;")[3..],
        [METHOD_REF, NAMED_TYPE, TYPE_ARGS, NAMED_TYPE]
    );
    assert_eq!(
        kinds_in_method("x = int[].class;")[3..],
        [CLASS_LITERAL, ARRAY_TYPE, PRIMITIVE_TYPE]
    );
    assert_eq!(
        kinds_in_method("this.<T>f();"),
        [
            EXPR_STMT,
            METHOD_CALL,
            THIS_EXPR,
            TYPE_ARGS,
            NAMED_TYPE,
            ARG_LIST
        ]
    );
    assert_eq!(
        kinds_in_method("x = new int[2][];")[3..],
        [ARRAY_CREATION_EXPR, PRIMITIVE_TYPE, DIM_EXPR, LITERAL]
    );
}

#[test]
fn switches_and_patterns() {
    accepts("class C { int m(Object o) { return switch (o) { case A a -> 1; default -> 2; }; } }");
    accepts(
        "class C { int m(Object o) { return switch (o) { \
         case Point(int x, var y) when x > 0 -> x; case null, default -> 0; }; } }",
    );
    accepts("class C { void m(E e) { switch (e) { case A, B: f(); break; default: } } }");
    accepts("class C { void m(E e) { switch (e) { case A -> f(); case B -> { } } } }");
    let kinds = kinds_in_method("if (o instanceof String s && s.isEmpty()) { }");
    assert!(kinds.contains(&TYPE_PATTERN), "{kinds:?}");
    let kinds = kinds_in_method("b = o instanceof String && c;");
    assert!(!kinds.contains(&TYPE_PATTERN), "{kinds:?}");
}

#[test]
fn annotated_array_dimensions() {
    accepts(
        "class C { int @A [] f; @B Object @A [] @A(1) [] m(String @A [] a, int @A ... b) { return null; } }",
    );
    accepts("class C { ThreadLocal<int @A []> t; int legacy @A [] = {}, other @A [] @B []; }");
    assert_eq!(
        kinds_in_method("int @A [] a = new int @A [3] @B [];"),
        [
            LOCAL_VAR_DECL,
            ARRAY_TYPE,
            PRIMITIVE_TYPE,
            ANNOTATION,
            NAME,
            VARIABLE_DECLARATOR,
            ARRAY_CREATION_EXPR,
            PRIMITIVE_TYPE,
            DIM_EXPR,
            ANNOTATION,
            NAME,
            LITERAL,
            ANNOTATION,
            NAME,
        ]
    );
    // Old-style brackets after the name, and casts.
    kinds_in_method("int a @A [] = {}; Object o = (Object @A []) a; for (int @A [] r : rows) {}");
    // An annotation that is not followed by brackets does not belong to the type.
    rejects("class C { int @A f; }");
}

#[test]
fn array_initializers_may_end_in_a_comma() {
    accepts("class C { int[] a = {}, b = {1}, c = {1,}, d = {,}; int[][] e = {{,}, {1,},}; }");
    accepts("@A({,}) class C { @B(names = {,}) int f; }");
    // One comma, after the last element or alone.
    rejects("class C { int[] a = {,,}; }");
    rejects("class C { int[] a = {1,,}; }");
    rejects("class C { int[] a = {,1}; }");
}

#[test]
fn names_have_any_character_java_allows() {
    // A currency sign, connecting punctuation, an accent of its own, and the
    // joiner that Persian words are written with.
    accepts("class C { int ¢, a‿b, e\u{301}, می\u{200c}خواهم, \u{1d49c}, 変数; }");
    rejects("class C { int \u{301}a; int a–b; }");
}

#[test]
fn contextual_keywords_are_identifiers() {
    accepts("class C { int record, var, yield, sealed, permits, when, module, open; }");
    accepts("class C { void m() { var var = 1; record = 2; yield = 3; sealed.permits(); } }");
    accepts("class C { void m() { record R(int x) {} enum E { A } interface I {} } }");
    accepts("open module a.b { requires transitive java.base; exports a.b to c, d; }");
}

#[test]
fn rejects_invalid_code() {
    rejects("class C { void m() { int x = ; } }");
    rejects("class C { void m() { foo(; } }");
    rejects("class C { void m() { try { } } }");
    rejects("class { }");
    rejects("class C { void m() { return 1 } }");
    rejects("class C extends { }");
    rejects("class C { void m() { String s = \"abc; } }");
    rejects("class C { void m() { x = #; } }");
}

#[test]
fn modern_java() {
    // JEP 511, module imports; `module` is still a name.
    accepts("import module java.base;\nimport module.Thing;\nclass C {}");
    // JEP 512, compact source files.
    accepts("int x = 1;\n<T> T f(T t) { return t; }\nvoid main() {}\nrecord P(int a) {}");
    rejects("package a;\nvoid main() {}");
    // JEP 456, unnamed variables and patterns.
    accepts("class C { void m() { for (var _ : xs) {} try (var _ = x) {} catch (E _) {} } }");
    accepts("class C { boolean m(Object o) { return o instanceof P(_, Q(var _, int y), _); } }");
    accepts("class C { F f = (_, _) -> 1; G g = _ -> 2; }");
    rejects("class C { int _; }");
    rejects("class C { void _() {} }");
    rejects("class C { void m(int _) {} }");
    rejects("class C { int m() { return _; } }");
    // JEP 513, statements before `super(...)`.
    accepts("class C { C() { int x = 1; super(x); } }");
}

#[test]
fn the_parts_of_a_file_come_in_order() {
    accepts("package a;; class C {};");
    rejects("import a.B; package c; class C {}");
    rejects("class C {} import a.B;");
    rejects("import a.B;; import a.C;");
}

#[test]
fn annotated_type_arguments_in_a_local_variable() {
    accepts("class C { void m() { List<@Size(max = 3) String> x = null; } }");
}

#[test]
fn members_that_are_no_members() {
    rejects("class C { public public int x; }");
    rejects("class C { foo() {} }");
    accepts("class C { <T> C() {} class D { D() {} } C(int x) {} }");
}

#[test]
fn skipped_tokens_are_one_error() {
    let parse = parse("class C {}\n) ) ) foo ) )\nclass D {}");
    assert_eq!(parse.errors().len(), 1, "{:?}", parse.errors());
}

#[test]
fn missing_tokens_are_reported_where_they_belong() {
    let text = "class C {\n  int f() {\n    int x = 1\n    return x;\n  }\n}\n";
    let parse = parse(text);
    let [error] = parse.errors() else {
        panic!("expected one error, got {:?}", parse.errors());
    };
    assert_eq!(error.message, "expected `;`");
    // Just after `1` on line 3, not at `return` on line 4.
    assert_eq!(
        u32::from(error.range.start()),
        text.find('1').unwrap() as u32 + 1
    );
    assert!(error.range.is_empty());
}

#[test]
fn recovers_from_garbage() {
    // Whatever the input, parsing terminates and loses no text.
    for text in [
        "}}}}",
        "class C { ) ) ) }",
        "@",
        "class C { void m() { (((( } }",
        "a b c d e",
        "",
    ] {
        let parse = parse(text);
        assert_eq!(parse.syntax().text().to_string(), text);
    }
}

#[test]
fn deep_nesting_does_not_overflow() {
    let depth = 5_000;
    let text = format!(
        "class C {{ int x = {}1{}; }}",
        "(".repeat(depth),
        ")".repeat(depth)
    );
    let parse = parse(&text);
    assert!(!parse.is_ok());
    assert_eq!(parse.syntax().text().to_string(), text);

    let text = format!("class C {{ void m() {{ {} }} }}", "if (a) ".repeat(depth));
    assert!(!weavejig_syntax::parse(&text).is_ok());

    // Long chains are loops, not recursion, so they are fine at any length.
    let text = format!("class C {{ int x = 1{}; }}", " + 1".repeat(depth));
    assert!(weavejig_syntax::parse(&text).is_ok());
}

/// What reads well enough but `javac` does not take: each of these was checked
/// against it.
#[test]
fn rejects_what_javac_rejects_in_a_method() {
    for statement in [
        // Not a statement.
        "a;",
        "(a);",
        "a[0];",
        "this.x;",
        "a.b(1) > c;",
        "(a++);",
        "-a;",
        "!f();",
        "a::b;",
        "a++.b();",
        "List<List<A> a = b;",
        "a ? b : c;",
        "new A[3];",
        "\"a\".b;",
        "this;",
        "int;",
        "for (;; i) {}",
        "switch (a) { case 1 -> b; }",
        "switch (a) { default -> 1; }",
        // Not a statement of its own.
        "if (a) int x = 1;",
        "for (;;) int x;",
        "while (a) class B {}",
        "a: int x;",
        // Resources.
        "try (a = new A()) {}",
        "try (a()) {}",
        // `<>` and arrays.
        "A<> a;",
        "a = (A<>) b;",
        "a = new A<B<>>();",
        "a = new A<>[1];",
        "a = A<>::new;",
        // Annotations are for the types of method references alone.
        "a = @T A.f;",
        "a = @T A.class;",
        "a = @T int[].class;",
        "a = @T new A();",
        "a = A.@T B::new;",
        "a = (A) @T B::new;",
        "a = new A[];",
        "a = new int[][3];",
        "a = new int[3] {1};",
        "a = A<B>.class;",
        // `var` and the other words that cannot be types.
        "var x = 1, y = 2;",
        "var[] x = a;",
        "var x[] = a;",
        "a = (var) b;",
        "a = b instanceof var c;",
        "switch (a) { case var x -> f(); }",
        "f((var a, int b) -> 1);",
        "f((final var a, int b) -> 1);",
        "f((int a, @T(1) var b) -> 1);",
        "f((var... a) -> 1);",
        "record x = 1;",
        "sealed x = 1;",
        "yield x[];",
        // Labels.
        "switch (a) { case default -> f(); }",
        "switch (a) { case 1 when b -> f(); }",
        // `super`, `this` and `void`.
        "a = super;",
        "a = A.super;",
        "a.this();",
        "void.foo();",
        // Modifiers.
        "public int x;",
        "static int x;",
        "private class B {}",
        "int _;",
        // Literals.
        "a = 09;",
        "a = 0b2;",
        "a = 1_;",
        "a = 0x_1;",
        "a = 'ab';",
        "a = \"\\q\";",
        "a = 1e999;",
        "a = 1e-999;",
        "a = 2147483648;",
        "a = b -2147483648;",
        "a = 0x1FFFFFFFF;",
        "a = 9223372036854775808L;",
    ] {
        rejects(&format!("class C {{ void m() {{ {statement} }} }}"));
    }
}

#[test]
fn rejects_what_javac_rejects_in_a_declaration() {
    for text in [
        "class C extends A, B {}",
        "class C extends A<> {}",
        "class C<T extends A<>> {}",
        "class var {}",
        "class record {}",
        "class yield {}",
        "enum E { , A }",
        "enum E { A B }",
        "record R(int a[]) {}",
        "record R(int a) { R { } }  class C { C { } }",
        "record R() { int a; }",
        "record R() { { } }",
        "interface I { I() {} }",
        "interface I { { } }",
        "interface I { static { } }",
        "interface I { int a; }",
        "interface I { int a = 1, b[]; }",
        "class C { void f() { interface I { int a; } } }",
        "@interface I { int a; }",
        "class C { <T> int a; }",
        "class C { void f() [] {} }",
        "class C { void f() { abstract int a; } }",
        "class C permits D {}",
        "class C { non-sealed int a; }",
        "class C { void f(int a, C this) {} }",
        "class C { void f() { for (var a = 1, b = 2;;) {} } }",
        "class C { void f() { super.super(); } }",
        "class C { void f() { try () {} } }",
        "class C { boolean a = b instanceof _; }",
        "class C { int a = new int(); }",
        "class C { int a = b.new C.D(); }",
        "class C { int a = b.new C[1]; }",
        "class C { int a = b.new int[1]; }",
        "class C { int a = b[0].class; }",
        "class C { int a = this.class; }",
        "class C { int a = b().this; }",
        "class C { String a = \"\"\"b\"\"\"; }",
        "non-sealed interface C permits D {}",
        "record R(final int a) {}",
        "class C { var x; }",
        "class C { var f() {} }",
        "class C { void f(var x) {} }",
        "class C { A<var> x; }",
        "class C { void x; }",
        "class C { public {} }",
        "class C { void f(int... a, int b) {} }",
        "class C { void f(int... a[]) {} }",
        "class C { void f(A @B c) {} }",
        "import a;",
        "import static a;",
        "public package a;",
        "module m { requires .a; }",
        "module m { requires static static a; }",
        "module m { provides a; }",
        "module m { exports a with b; }",
        "module m { uses a, b; }",
        "module m { foo a; }",
    ] {
        rejects(text);
    }
}

#[test]
fn accepts_what_is_close_to_that() {
    for statement in [
        "a++;",
        "--a;",
        "a = b;",
        "f();",
        "new A();",
        "a.new B();",
        "a = @T A::new;",
        "a = (A<B>) @T A::new;",
        "f(@T(1) int @T []::new, @T A<@T B>::new);",
        "this.f();",
        "super.f();",
        "for (i = 0, j++; ; i--, f()) {}",
        "x = switch (a) { default -> 1; };",
        "switch (a) { case 1 -> f(); default -> throw b; }",
        "switch (a) { case null, default -> f(); }",
        "switch (a) { case A(var x) when x -> f(); }",
        "switch (a) { case A b when new C[] {(c) -> d} -> {} }",
        "switch (a) { case A b when switch (c) { case 1 -> d -> e; } -> {} }",
        "a: for (;;) {}",
        "if (a) { int x; }",
        "try (a; b.c; this.d; var e = f()) {}",
        "a = new A<>() {};",
        "a = b.new C<>();",
        "a = new int[3][][];",
        "a = new int[][] {{1}};",
        "a = A.super::f;",
        "a = int[].class;",
        "var x = 1;",
        "final var x = 1;",
        "var = 1;",
        "f((var a, var b) -> 1);",
        "f((final var a, var b) -> 1);",
        "f((var a, @T(1) final var b) -> 1);",
        "f((@T var a, final var b, var c) -> 1);",
        "record.foo(1);",
        "a = record.class;",
        "yield[1] = 2;",
        "int _ = 1;",
        "A<@B ? extends C> a;",
        "abstract class B {}",
        "final @A int x;",
        "enum E {}",
        "a = 0;",
        "a = 0_7;",
        "a = 1__0;",
        "a = 09.5;",
        "a = 08f;",
        "a = -2147483648;",
        "a = - 2147483648;",
        "a = 0xFFFFFFFF;",
        "a = -9223372036854775808L;",
        "a = 0e0;",
        "a = 0x1.8p1;",
        "a = 1.e3;",
        "a = .5f;",
        "a = \"\\s\\377\\u0041\\\"\";",
        "a = '\\u0041';",
        "a = '\\377';",
        "a = 'é';",
    ] {
        accepts(&format!("class C {{ void m() {{ {statement} }} }}"));
    }
    for text in [
        "class C { <T> C() { <T>this(); } }",
        "class C { static {} {} }",
        "enum E { , }",
        "class C { int var, record, yield; }",
        "class C { void f(int[]... a) {} }",
        "class C { void f(A @B... c) {} }",
        "record R(@A int[] a, int... b) {}",
        "record R(A<int[], B> a, @A(b < 1) B<int[]> c) {}",
        "record R(int a) { static int b; static { } R { } class C { int d; { } C() {} } }",
        "interface I { int a = 1, b = new C() { int c; { } }.c; class D { int e; D() {} } }",
        "sealed @A class C permits D {}",
        "sealed enum E {}",
        "module m { requires transitive; }",
        "module m { requires static transitive a.b; }",
        "open module m { exports a.b to c, d; opens a; uses a.B; provides a.B with c.D, e.F; }",
    ] {
        accepts(text);
    }
}
