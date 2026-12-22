//! The layout rules: what each reports, what its options change, and
//! that its fix leaves nothing for it to report. The lines expected are
//! the ones Checkstyle 14.4.0 reports for the same text and settings.

use weavejig_linter::{RawValue, RuleSet, fix_all, lint};
use weavejig_syntax::{LineIndex, parse};

fn rules_with(rule: &str, options: &[(&str, RawValue)]) -> RuleSet {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    rules
}

/// The 1-based lines `rule` reports in `text` with `options` set, each
/// line once.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let rules = rules_with(rule, options);
    let index = LineIndex::new(text);
    let mut lines: Vec<u32> = lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule, "{}", d.message);
            index.line_col(text, d.range.start()).line
        })
        .collect();
    lines.dedup();
    lines
}

/// Checks what a rule reports, then that fixing leaves it nothing to
/// report, changes nothing but whitespace or the order of lines, and
/// still parses.
fn check(rule: &str, options: &[(&str, RawValue)], text: &str, expected: &[u32]) {
    assert_eq!(
        lines_with(rule, options, text),
        expected,
        "{rule} {options:?}"
    );
    let fixed = fix_all(text, &rules_with(rule, options)).text;
    assert!(parse(&fixed).errors().is_empty(), "{rule}: {fixed}");
    let squeeze = |text: &str| text.split_whitespace().collect::<String>();
    if squeeze(&fixed) != squeeze(text) {
        // The rules about imports move whole lines.
        let sorted = |text: &str| {
            let mut lines: Vec<String> = text
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect();
            lines.sort();
            lines
        };
        assert_eq!(sorted(&fixed), sorted(text), "{rule}: {fixed}");
    }
    assert_eq!(
        fix_all(&fixed, &rules_with(rule, options)).text,
        fixed,
        "{rule}: fixing twice"
    );
    fixed_lines(rule, options, &fixed);
}

/// What is left after fixing: nothing, for the rules whose every
/// diagnostic has a fix.
fn fixed_lines(rule: &str, options: &[(&str, RawValue)], fixed: &str) {
    let left = lines_with(rule, options, fixed);
    assert!(
        left.is_empty(),
        "{rule} {options:?}: {left:?} left in\n{fixed}"
    );
}

#[test]
fn annotation_location() {
    let text = r#"class C {
  @Override public String toString() { return ""; }
  @Deprecated
  void ok() {}
  @SuppressWarnings("a") @Deprecated void two() {}
  @Deprecated int field;
  @SuppressWarnings("b") int other;
    @Deprecated
  void indented() {}
}
"#;
    check("annotation-location", &[], text, &[5, 7]);
}

#[test]
fn annotation_location_never_on_the_line() {
    let text = r#"class C {
  @Override public String toString() { return ""; }
  @Deprecated
  void ok() {}
  @SuppressWarnings("a") @Deprecated void two() {}
  @Deprecated int field;
  @SuppressWarnings("b") int other;
    @Deprecated
  void indented() {}
}
"#;
    check(
        "annotation-location",
        &[(
            "allow-sameline-single-parameterless-annotation",
            RawValue::Bool(false),
        )],
        text,
        &[2, 5, 6, 7],
    );
}

#[test]
fn annotation_location_any_on_the_line() {
    let text = r#"class C {
  @Override public String toString() { return ""; }
  @Deprecated
  void ok() {}
  @SuppressWarnings("a") @Deprecated void two() {}
  @Deprecated int field;
  @SuppressWarnings("b") int other;
    @Deprecated
  void indented() {}
}
"#;
    check(
        "annotation-location",
        &[("allow-sameline-multiple-annotations", RawValue::Bool(true))],
        text,
        &[],
    );
}

#[test]
fn annotation_location_with_arguments_on_the_line() {
    let text = r#"class C {
  @Override public String toString() { return ""; }
  @Deprecated
  void ok() {}
  @SuppressWarnings("a") @Deprecated void two() {}
  @Deprecated int field;
  @SuppressWarnings("b") int other;
    @Deprecated
  void indented() {}
}
"#;
    check(
        "annotation-location",
        &[(
            "allow-sameline-parameterized-annotation",
            RawValue::Bool(true),
        )],
        text,
        &[5],
    );
}

#[test]
fn annotation_location_of_fields_only() {
    let text = r#"class C {
  @Override public String toString() { return ""; }
  @Deprecated
  void ok() {}
  @SuppressWarnings("a") @Deprecated void two() {}
  @Deprecated int field;
  @SuppressWarnings("b") int other;
    @Deprecated
  void indented() {}
}
"#;
    check(
        "annotation-location",
        &[("tokens", RawValue::List(vec!["variable-def".to_string()]))],
        text,
        &[7],
    );
}

#[test]
fn left_curly() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check("left-curly", &[], text, &[2, 4, 24, 25, 28]);
}

#[test]
fn left_curly_on_a_new_line() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "left-curly",
        &[("option", RawValue::Str("nl".to_string()))],
        text,
        &[5, 8, 11, 14, 17, 20, 24, 25, 27, 28, 29],
    );
}

#[test]
fn left_curly_on_a_new_line_on_wrap() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "left-curly",
        &[("option", RawValue::Str("nlow".to_string()))],
        text,
        &[2, 4],
    );
}

#[test]
fn left_curly_of_enums_too() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "left-curly",
        &[("ignore-enums", RawValue::Bool(false))],
        text,
        &[2, 4, 24, 25, 28, 29],
    );
}

#[test]
fn left_curly_of_methods_only() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "left-curly",
        &[("tokens", RawValue::List(vec!["method-def".to_string()]))],
        text,
        &[4, 28],
    );
}

#[test]
fn right_curly() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check("right-curly", &[], text, &[7, 13, 16]);
}

#[test]
fn right_curly_alone() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "right-curly",
        &[("option", RawValue::Str("alone".to_string()))],
        text,
        &[24],
    );
}

#[test]
fn right_curly_alone_or_on_one_line() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "right-curly",
        &[("option", RawValue::Str("alone-or-singleline".to_string()))],
        text,
        &[],
    );
}

#[test]
fn right_curly_of_methods() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "right-curly",
        &[
            ("option", RawValue::Str("alone".to_string())),
            (
                "tokens",
                RawValue::List(vec![
                    "method-def".to_string(),
                    "class-def".to_string(),
                    "literal-while".to_string(),
                ]),
            ),
        ],
        text,
        &[25, 27, 28],
    );
}

#[test]
fn google_right_curly() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "google-right-curly",
        &[],
        text,
        &[7, 13, 16, 22, 24, 25, 27, 28],
    );
}

#[test]
fn paren_pad() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check("paren-pad", &[], text, &[2, 3, 4, 6, 8, 11]);
}

#[test]
fn paren_pad_with_spaces() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "paren-pad",
        &[("option", RawValue::Str("space".to_string()))],
        text,
        &[3, 4, 5, 6, 13],
    );
}

#[test]
fn paren_pad_of_calls_only() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "paren-pad",
        &[("tokens", RawValue::List(vec!["method-call".to_string()]))],
        text,
        &[3, 4],
    );
}

#[test]
fn typecast_paren_pad() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check("typecast-paren-pad", &[], text, &[7]);
}

#[test]
fn typecast_paren_pad_with_spaces() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "typecast-paren-pad",
        &[("option", RawValue::Str("space".to_string()))],
        text,
        &[7],
    );
}

#[test]
fn method_param_pad() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check("method-param-pad", &[], text, &[5, 13, 15]);
}

#[test]
fn method_param_pad_with_a_space() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "method-param-pad",
        &[("option", RawValue::Str("space".to_string()))],
        text,
        &[2, 3, 4, 13],
    );
}

#[test]
fn method_param_pad_over_lines() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "method-param-pad",
        &[("allow-line-breaks", RawValue::Bool(true))],
        text,
        &[5, 15],
    );
}

#[test]
fn empty_for_initializer_pad() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check("empty-for-initializer-pad", &[], text, &[10]);
}

#[test]
fn empty_for_initializer_pad_with_a_space() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "empty-for-initializer-pad",
        &[("option", RawValue::Str("space".to_string()))],
        text,
        &[9],
    );
}

#[test]
fn empty_for_iterator_pad() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check("empty-for-iterator-pad", &[], text, &[9]);
}

#[test]
fn empty_for_iterator_pad_with_a_space() {
    let text = r#"class C {
  void m( int x, int y ) {
    m(x, y );
    m( x, y);
    m (x, y);
    int z = ( x + y ) * (x - y);
    long w = ( long ) z + (long ) x + ( long) y + (long) z;
    for ( int i = 0; i < x; i++ ) { }
    for (; x < 3; ) { }
    for ( ; x < 3;) { }
    if ( x > 0 ) { }
    m
        (x, y);
  }
  C () { }
}
"#;
    check(
        "empty-for-iterator-pad",
        &[("option", RawValue::Str("space".to_string()))],
        text,
        &[10],
    );
}

#[test]
fn whitespace_around() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "whitespace-around",
        &[],
        text,
        &[11, 12, 13, 21, 23, 24, 25, 26],
    );
}

#[test]
fn whitespace_around_empty_bodies() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "whitespace-around",
        &[
            ("allow-empty-methods", RawValue::Bool(true)),
            ("allow-empty-lambdas", RawValue::Bool(true)),
            ("allow-empty-loops", RawValue::Bool(true)),
        ],
        text,
        &[11, 12, 13, 21, 26],
    );
}

#[test]
fn whitespace_around_some_tokens() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "whitespace-around",
        &[(
            "tokens",
            RawValue::List(vec![
                "assign".to_string(),
                "plus".to_string(),
                "lcurly".to_string(),
                "rcurly".to_string(),
                "question".to_string(),
                "colon".to_string(),
            ]),
        )],
        text,
        &[11, 21, 23, 24, 25, 26],
    );
}

#[test]
fn whitespace_after() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("whitespace-after", &[], text, &[6, 7, 8, 13, 14, 15, 26]);
}

#[test]
fn whitespace_after_commas() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "whitespace-after",
        &[("tokens", RawValue::List(vec!["comma".to_string()]))],
        text,
        &[6, 7, 8],
    );
}

#[test]
fn no_whitespace_after() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("no-whitespace-after", &[], text, &[5, 6, 10, 18, 20]);
}

#[test]
fn no_whitespace_after_on_a_line() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "no-whitespace-after",
        &[("allow-line-breaks", RawValue::Bool(false))],
        text,
        &[6, 22],
    );
}

#[test]
fn no_whitespace_after_some_tokens() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "no-whitespace-after",
        &[(
            "tokens",
            RawValue::List(vec![
                "dot".to_string(),
                "typecast".to_string(),
                "lnot".to_string(),
            ]),
        )],
        text,
        &[16, 18, 20],
    );
}

#[test]
fn no_whitespace_before() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("no-whitespace-before", &[], text, &[4, 6, 9, 13, 14, 17]);
}

#[test]
fn no_whitespace_before_over_lines() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "no-whitespace-before",
        &[("allow-line-breaks", RawValue::Bool(true))],
        text,
        &[],
    );
}

#[test]
fn no_whitespace_before_dots() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check(
        "no-whitespace-before",
        &[(
            "tokens",
            RawValue::List(vec!["dot".to_string(), "comma".to_string()]),
        )],
        text,
        &[4, 6, 17, 18],
    );
}

#[test]
fn generic_whitespace() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("generic-whitespace", &[], text, &[7, 19, 23]);
}

#[test]
fn array_bracket_no_whitespace() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("array-bracket-no-whitespace", &[], text, &[5, 9, 10]);
}

#[test]
fn single_space_separator() {
    let text = r#"class C {
  int  a = 1;
  int b =  2;  // comment
  int c = 3; //  comment
  void m(int x,  int y) {
    x =  y;   /* c */
    x = y;
  }
}
"#;
    check("single-space-separator", &[], text, &[2, 3, 5, 6]);
}

#[test]
fn single_space_separator_before_comments() {
    let text = r#"class C {
  int  a = 1;
  int b =  2;  // comment
  int c = 3; //  comment
  void m(int x,  int y) {
    x =  y;   /* c */
    x = y;
  }
}
"#;
    check(
        "single-space-separator",
        &[("validate-comments", RawValue::Bool(true))],
        text,
        &[2, 3, 5, 6],
    );
}

#[test]
fn whitespace_before_empty_body() {
    let text = r#"import java.util.List;
import java.util.Map;

class C<T , U> {
  int [] a = new int [3];
  int[] b = { 1,2 , 3 };
  Map<String,List <String>> m;
  void m(int x,int y) {
    a[ 0 ] = x ++;
    a [1] = - y;
    x = x+y;
    x +=1;
    if(x > 0){ x --; }
    for (int i = 0;i < x ; i++) { }
    int z = (int)x;
    Object o = (Object) this;
    m(x , y) ;
    this . m(x, y);
    C.<String> g();
    boolean t = ! (x > y);
    x = x > 0 ?y: x;
  }
  static <V>void g() {}
  void e() {}
  void f(){}
  void lambda() { Runnable r = ()->{}; }
}
"#;
    check("whitespace-before-empty-body", &[], text, &[25, 26]);
}

#[test]
fn no_whitespace_before_case_default_colon() {
    let text = r#"class C {
  void m(int x) {
    switch (x) {
      case 1 : break;
      case 2: break;
      case 3
          : break;
      default : break;
    }
  }
}
"#;
    check(
        "no-whitespace-before-case-default-colon",
        &[],
        text,
        &[4, 7, 8],
    );
}

#[test]
fn operator_wrap() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check("operator-wrap", &[], text, &[11, 15, 17]);
}

#[test]
fn operator_wrap_at_the_end() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "operator-wrap",
        &[("option", RawValue::Str("eol".to_string()))],
        text,
        &[14, 20, 21, 31],
    );
}

#[test]
fn operator_wrap_of_some_tokens() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "operator-wrap",
        &[(
            "tokens",
            RawValue::List(vec!["plus".to_string(), "assign".to_string()]),
        )],
        text,
        &[11],
    );
}

#[test]
fn separator_wrap() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check("separator-wrap", &[], text, &[5, 25, 27]);
}

#[test]
fn separator_wrap_on_a_new_line() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "separator-wrap",
        &[("option", RawValue::Str("nl".to_string()))],
        text,
        &[6, 22, 28],
    );
}

#[test]
fn separator_wrap_of_dots() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "separator-wrap",
        &[
            ("tokens", RawValue::List(vec!["dot".to_string()])),
            ("option", RawValue::Str("nl".to_string())),
        ],
        text,
        &[6, 22],
    );
}

#[test]
fn no_line_wrap() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check("no-line-wrap", &[], text, &[1, 4, 6]);
}

#[test]
fn no_line_wrap_of_methods() {
    let text = r#"package
    a.b;

import java.util
    .List;
import static java.lang.Math.
    max;

class C {
  int m(int x, int y, StringBuilder s) {
    int a = x +
        y;
    int b = x
        + y;
    boolean c = x > 0 &&
        y > 0;
    int d = x > 0 ? x :
        y;
    int e = x > 0
        ? x
        : y;
    s.append(x).
        append(y);
    s.append(x)
        .append(y);
    m(x
        , y, s);
    m(x,
        y, s);
    return a
        + b;
  }
}
"#;
    check(
        "no-line-wrap",
        &[(
            "tokens",
            RawValue::List(vec!["method-def".to_string(), "import".to_string()]),
        )],
        text,
        &[4],
    );
}

#[test]
fn import_order() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check("import-order", &[], text, &[4, 5, 7, 10, 11]);
}

#[test]
fn import_order_in_groups() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check(
        "import-order",
        &[
            (
                "groups",
                RawValue::List(vec![
                    "java".to_string(),
                    "javax".to_string(),
                    "org".to_string(),
                    "com".to_string(),
                ]),
            ),
            ("separated", RawValue::Bool(true)),
            ("option", RawValue::Str("top".to_string())),
        ],
        text,
        &[4, 5, 8, 9, 10, 11],
    );
}

#[test]
fn import_order_statics_last() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check(
        "import-order",
        &[
            ("option", RawValue::Str("bottom".to_string())),
            ("sort-static-imports-alphabetically", RawValue::Bool(true)),
        ],
        text,
        &[4, 5, 7, 10, 11],
    );
}

#[test]
fn import_order_unordered() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check(
        "import-order",
        &[
            ("ordered", RawValue::Bool(false)),
            ("option", RawValue::Str("inflow".to_string())),
        ],
        text,
        &[7],
    );
}

#[test]
fn custom_import_order() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check("custom-import-order", &[], text, &[7]);
}

#[test]
fn custom_import_order_by_rules() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check(
        "custom-import-order",
        &[
            (
                "custom-import-order-rules",
                RawValue::List(vec![
                    "STATIC".to_string(),
                    "STANDARD_JAVA_PACKAGE".to_string(),
                    "THIRD_PARTY_PACKAGE".to_string(),
                ]),
            ),
            ("sort-imports-in-group-alphabetically", RawValue::Bool(true)),
        ],
        text,
        &[4, 5, 8, 9, 11],
    );
}

#[test]
fn custom_import_order_unseparated() {
    let text = r#"package a;

import static java.util.Objects.requireNonNull;
import java.util.List;
import java.io.File;

import com.example.Thing;
import javax.swing.JFrame;
import static java.lang.Math.max;
import org.example.Other;
import java.util.ArrayList;

class C { }
"#;
    check(
        "custom-import-order",
        &[
            (
                "custom-import-order-rules",
                RawValue::List(vec![
                    "THIRD_PARTY_PACKAGE".to_string(),
                    "STATIC".to_string(),
                ]),
            ),
            ("separate-line-between-groups", RawValue::Bool(false)),
        ],
        text,
        &[4, 5, 7, 8, 10, 11],
    );
}

#[test]
fn indentation() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[],
        text,
        &[3, 6, 8, 12, 13, 14, 21, 26, 30, 37],
    );
}

#[test]
fn indentation_by_two() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[
            ("basic-offset", RawValue::Int(2)),
            ("case-indent", RawValue::Int(2)),
            ("throws-indent", RawValue::Int(4)),
            ("line-wrapping-indentation", RawValue::Int(4)),
            ("array-init-indent", RawValue::Int(2)),
        ],
        text,
        &[
            2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 24, 26, 28,
            29, 32, 33, 35, 36, 37, 38,
        ],
    );
}

#[test]
fn indentation_of_cases() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[("case-indent", RawValue::Int(0))],
        text,
        &[3, 6, 8, 15, 16, 17, 18, 21, 26, 30, 37],
    );
}

#[test]
fn indentation_of_throws() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[("throws-indent", RawValue::Int(8))],
        text,
        &[3, 6, 8, 12, 13, 14, 21, 26, 30, 37],
    );
}

#[test]
fn indentation_of_wrapped_lines() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[("line-wrapping-indentation", RawValue::Int(2))],
        text,
        &[3, 6, 8, 12, 13, 14, 26, 30, 37],
    );
}

#[test]
fn indentation_strict() {
    let text = r#"class C {
    int a;
      int b;
    void m(int x) {
        if (x > 0) {
          x++;
        }
          else {
            x--;
        }
        switch (x) {
        case 1:
            x++;
            break;
            case 2:
                x--;
                break;
            default:
        }
        int y = x
          + 1;
        m(x
            + y);
        int[] v = {
            1,
              2,
        };
        Runnable r = () -> {
            m(1);
          m(2);
        };
    }
    void n()
            throws Exception {
    }
    void o()
      throws Exception {
    }
}
"#;
    check(
        "indentation",
        &[("force-strict-condition", RawValue::Bool(true))],
        text,
        &[3, 6, 8, 12, 13, 14, 21, 26, 30, 34, 37],
    );
}

#[test]
fn indentation_of_braces() {
    let text = r#"class C
{
  void m(int x)
  {
    if (x > 0) {
      x++;
    }
    else {
      x--;
    }
    try {
      x++;
    }
    catch (RuntimeException e) {
      x--;
    }
    finally {
      x = 0;
    }
    do {
      x++;
    }
    while (x < 3);
    if (x > 1) { x++; } else { x--; }
    while (x > 0) { x--; }
  }
  void one() { }
  void two() { int y = 0; }
  enum E { A, B }
}
"#;
    check(
        "indentation",
        &[("brace-adjustment", RawValue::Int(2))],
        text,
        &[
            2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 28, 29, 30,
        ],
    );
}

#[test]
fn empty_line_separator() {
    let text = r#"package a;
import java.util.List;
class C {
  int a;
  int b;

  int c;
  void m() {}
  void n() {}


  void o() {

    int x = 0;


    x++;
  }
  static { }
  { }
  C() {}
  class D {}
  enum E { A }
  interface F {}
}
"#;
    check(
        "empty-line-separator",
        &[],
        text,
        &[2, 3, 5, 8, 9, 19, 20, 21, 22, 23, 24],
    );
}

#[test]
fn empty_line_separator_once() {
    let text = r#"package a;
import java.util.List;
class C {
  int a;
  int b;

  int c;
  void m() {}
  void n() {}


  void o() {

    int x = 0;


    x++;
  }
  static { }
  { }
  C() {}
  class D {}
  enum E { A }
  interface F {}
}
"#;
    check(
        "empty-line-separator",
        &[("allow-multiple-empty-lines", RawValue::Bool(false))],
        text,
        &[2, 3, 5, 8, 9, 12, 19, 20, 21, 22, 23, 24],
    );
}

#[test]
fn empty_line_separator_inside_members() {
    let text = r#"package a;
import java.util.List;
class C {
  int a;
  int b;

  int c;
  void m() {}
  void n() {}


  void o() {

    int x = 0;


    x++;
  }
  static { }
  { }
  C() {}
  class D {}
  enum E { A }
  interface F {}
}
"#;
    check(
        "empty-line-separator",
        &[(
            "allow-multiple-empty-lines-inside-class-members",
            RawValue::Bool(false),
        )],
        text,
        &[2, 3, 5, 8, 9, 14, 19, 20, 21, 22, 23, 24],
    );
}

#[test]
fn empty_line_separator_between_fields() {
    let text = r#"package a;
import java.util.List;
class C {
  int a;
  int b;

  int c;
  void m() {}
  void n() {}


  void o() {

    int x = 0;


    x++;
  }
  static { }
  { }
  C() {}
  class D {}
  enum E { A }
  interface F {}
}
"#;
    check(
        "empty-line-separator",
        &[("allow-no-empty-line-between-fields", RawValue::Bool(true))],
        text,
        &[2, 3, 8, 9, 19, 20, 21, 22, 23, 24],
    );
}

#[test]
fn empty_line_separator_of_methods() {
    let text = r#"package a;
import java.util.List;
class C {
  int a;
  int b;

  int c;
  void m() {}
  void n() {}


  void o() {

    int x = 0;


    x++;
  }
  static { }
  { }
  C() {}
  class D {}
  enum E { A }
  interface F {}
}
"#;
    check(
        "empty-line-separator",
        &[(
            "tokens",
            RawValue::List(vec!["method-def".to_string(), "ctor-def".to_string()]),
        )],
        text,
        &[9, 19, 22],
    );
}

#[test]
fn comments_indentation() {
    let text = r#"class C {
    // fine
    int a;
      // too far in
    int b;
  /* too far out */
    int c;

    void m(int x) {
        // fine
        x++;
            // too far in
        x--;
        if (x > 0) {
            x++;
            // level with the statement
        }
        if (x > 1) {
            x++;
        // level with the brace
        }
        switch (x) {
            case 1:
                x++;
                // fall through
            case 2:
                x--;
            // before the label
            default:
              // neither
        }
        m(x
            // inside
            + 1);
    }
}
"#;
    check("comments-indentation", &[], text, &[4, 6, 12, 20]);
}

#[test]
fn comments_indentation_of_line_comments() {
    let text = r#"class C {
    // fine
    int a;
      // too far in
    int b;
  /* too far out */
    int c;

    void m(int x) {
        // fine
        x++;
            // too far in
        x--;
        if (x > 0) {
            x++;
            // level with the statement
        }
        if (x > 1) {
            x++;
        // level with the brace
        }
        switch (x) {
            case 1:
                x++;
                // fall through
            case 2:
                x--;
            // before the label
            default:
              // neither
        }
        m(x
            // inside
            + 1);
    }
}
"#;
    check(
        "comments-indentation",
        &[(
            "tokens",
            RawValue::List(vec!["single-line-comment".to_string()]),
        )],
        text,
        &[4, 12, 20],
    );
}

#[test]
fn comments_indentation_of_block_comments() {
    let text = r#"class C {
    // fine
    int a;
      // too far in
    int b;
  /* too far out */
    int c;

    void m(int x) {
        // fine
        x++;
            // too far in
        x--;
        if (x > 0) {
            x++;
            // level with the statement
        }
        if (x > 1) {
            x++;
        // level with the brace
        }
        switch (x) {
            case 1:
                x++;
                // fall through
            case 2:
                x--;
            // before the label
            default:
              // neither
        }
        m(x
            // inside
            + 1);
    }
}
"#;
    check(
        "comments-indentation",
        &[(
            "tokens",
            RawValue::List(vec!["block-comment-begin".to_string()]),
        )],
        text,
        &[6],
    );
}

#[test]
fn text_block_google_style_formatting() {
    let text = r#"class C {
  String a = """
      fine
      """;
  String b = """
      closing on the text""";
  String c =
      """
      on a line of its own
      """;
  String d = """
      closing too far in
          """;
  String e =
      """
        closing and text too far in
        """;
  void m() {
    m2("""
        opening after a paren
        """);
    m2(
        """
        fine
        """);
  }
  void m2(String s) {}
}
"#;
    let options = [];
    assert_eq!(
        lines_with("text-block-google-style-formatting", &options, text),
        [2, 4, 5, 6, 11, 13, 17, 19, 21]
    );
    // Only quotes that start a line and close on one of their own are moved: a line break
    // added after `=` or before the closing quotes is left to the writer.
    let fixed = fix_all(
        text,
        &rules_with("text-block-google-style-formatting", &options),
    )
    .text;
    assert_eq!(
        lines_with("text-block-google-style-formatting", &options, &fixed),
        [2, 4, 5, 6, 11, 13, 19, 21]
    );
}

/// The text after fixing with one rule, and how many fixes that took.
fn fixed_by(rule: &str, options: &[(&str, RawValue)], text: &str) -> (String, usize) {
    let outcome = fix_all(text, &rules_with(rule, options));
    (outcome.text, outcome.fixed)
}

#[test]
fn no_whitespace_after_keeps_signs_apart() {
    // `--y` and `++y` are other operators than `- -y` and `+ +y`.
    let text = "class C {
  int a(int y) { return - -y; }
  int b(int y) { return + +y; }
  int c(int y) { return - --y; }
  int d(int y) { return + ++y; }
}
";
    assert_eq!(lines_with("no-whitespace-after", &[], text), [2, 3, 4, 5]);
    assert_eq!(
        fixed_by("no-whitespace-after", &[], text),
        (text.to_string(), 0)
    );
    // Other signs do not join.
    let mixed = "class C { int a(int y) { return - +y + - y; } }\n";
    assert_eq!(
        fixed_by("no-whitespace-after", &[], mixed).0,
        "class C { int a(int y) { return -+y + -y; } }\n"
    );
}

#[test]
fn imports_with_a_comment_after_the_last_are_left_alone() {
    // The comment is about the import it follows, and would stay behind.
    for comment in ["// NOPMD", "/* used by Javadoc */"] {
        let text =
            format!("import java.util.Set;\nimport java.util.List; {comment}\n\nclass C {{}}\n");
        assert_eq!(lines_with("import-order", &[], &text), [2]);
        assert_eq!(fixed_by("import-order", &[], &text), (text.clone(), 0));
        let custom = [
            (
                "custom-import-order-rules",
                RawValue::List(vec!["third-party-package".to_string()]),
            ),
            ("sort-imports-in-group-alphabetically", RawValue::Bool(true)),
        ];
        assert_eq!(lines_with("custom-import-order", &custom, &text), [2]);
        assert_eq!(
            fixed_by("custom-import-order", &custom, &text),
            (text.clone(), 0)
        );
    }
    // A comment on the next line is not about the import.
    assert_eq!(
        fixed_by(
            "import-order",
            &[],
            "import java.util.Set;\nimport java.util.List;\n// About C.\nclass C {}\n"
        )
        .0,
        "import java.util.List;\nimport java.util.Set;\n// About C.\nclass C {}\n"
    );
}

#[test]
fn options_may_be_spelled_as_checkstyle_does() {
    let text = "class C {\n  void f()\n  {\n    int x = 1 +\n        2;\n  }\n}\n";
    let str = |value: &str| RawValue::Str(value.to_string());
    let list = |value: &str| RawValue::List(vec![value.to_string()]);
    assert_eq!(
        lines_with("left-curly", &[("option", str("NL"))], text),
        [1]
    );
    assert_eq!(
        lines_with(
            "left-curly",
            &[("option", str("nl")), ("tokens", list("CLASS_DEF"))],
            text
        ),
        [1]
    );
    assert!(lines_with("operator-wrap", &[("option", str("EOL"))], text).is_empty());
    let single = "class C {\n  void f(boolean a) {\n    if (a) { f(a); }\n  }\n}\n";
    assert!(
        lines_with(
            "right-curly",
            &[("option", str("ALONE_OR_SINGLELINE"))],
            single
        )
        .is_empty()
    );
}

#[test]
fn annotations_are_not_levelled_with_one_that_does_not_start_its_line() {
    for text in [
        "class C {\n    /** Doc. */ @Deprecated\n    @SuppressWarnings(\"x\")\n    int x;\n}\n",
        "class C { @Deprecated\n    @SuppressWarnings(\"x\")\n    int x;\n}\n",
    ] {
        assert!(!lines_with("annotation-location", &[], text).is_empty());
        assert_eq!(
            fixed_by("annotation-location", &[], text),
            (text.to_string(), 0)
        );
    }
}
