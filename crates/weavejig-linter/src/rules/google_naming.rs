//! Naming rules of the Google Java Style Guide that a regular expression
//! cannot say: where underscores and runs of capitals may be.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// What is wrong with a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Problem {
    /// An underscore somewhere it may not be.
    Underscore,
    /// Anything else about the name's form.
    Format,
}

/// How a kind of name may be written.
#[derive(Debug, Clone, Copy)]
struct Style {
    /// Whether an underscore may separate two letters, as in the name of a
    /// test: `transfer_failsWhenEmpty`. Each part is then a name by itself.
    words_in_underscores: bool,
    /// Whether two capitals may follow each other, as in `parseXML`.
    consecutive_capitals: bool,
}

/// Checks a name against lower camel case as the style guide has it: it
/// starts with a lower-case letter, is at least two characters long, does
/// not start with a single lower-case letter before a capital (`mValue`),
/// and is made of ASCII letters and digits. An underscore may only be
/// between two digits, as in `guava33_4_5`.
fn problem(name: &str, style: Style) -> Option<Problem> {
    let chars: Vec<char> = name.chars().collect();
    let between = |index: usize, class: fn(&char) -> bool| {
        index > 0
            && chars.get(index - 1).is_some_and(class)
            && chars.get(index + 1).is_some_and(class)
    };
    let mut parts: Vec<&[char]> = Vec::new();
    let mut start = 0;
    for (index, c) in chars.iter().enumerate() {
        if *c != '_' {
            continue;
        }
        if between(index, char::is_ascii_digit) {
            continue;
        }
        if style.words_in_underscores && between(index, char::is_ascii_alphabetic) {
            parts.push(&chars[start..index]);
            start = index + 1;
            continue;
        }
        return Some(Problem::Underscore);
    }
    parts.push(&chars[start..]);

    let well_formed = |part: &[char]| {
        let allowed = part.iter().all(|c| c.is_ascii_alphanumeric() || *c == '_');
        let starts =
            part.len() >= 2 && part[0].is_ascii_lowercase() && !part[1].is_ascii_uppercase();
        let capitals = style.consecutive_capitals
            || !part
                .windows(2)
                .any(|pair| pair[0].is_ascii_uppercase() && pair[1].is_ascii_uppercase());
        // A number written with underscores is the last thing in a name.
        let number_ends_word = !number_then_more(part);
        allowed && starts && capitals && number_ends_word
    };
    (!parts.into_iter().all(well_formed)).then_some(Problem::Format)
}

/// Whether a number written with underscores (`1_2`) is followed by
/// anything else: `x86_64With`.
fn number_then_more(part: &[char]) -> bool {
    let mut after_underscore = false;
    for c in part {
        match c {
            '_' => after_underscore = true,
            c if c.is_ascii_digit() => {}
            _ if after_underscore => return true,
            _ => {}
        }
    }
    false
}

// --- Methods ------------------------------------------------------------------------

/// Method names are lower camel case: `parseXml`, not `parseXML` or
/// `ParseXml`, and not `mParse`. An underscore is only for numbers, as in
/// `guava33_4_5`.
///
/// The name of a test method (one annotated `@Test`, `@ParameterizedTest`,
/// `@RepeatedTest` or `@TestFactory`) may also have underscores between
/// its parts, each of which is lower camel case:
/// `transfer_failsWhenEmpty`.
///
/// Methods annotated `@Override` do not choose their names and are left
/// alone.
pub(crate) struct GoogleMethodName;

static METHOD_META: RuleMeta = RuleMeta::new(
    "google-method-name",
    "method names should be lower camel case, as the Google Java Style Guide has it",
)
.checkstyle("GoogleMethodName")
.opt_in();

const TEST_ANNOTATIONS: [&str; 4] = ["Test", "ParameterizedTest", "RepeatedTest", "TestFactory"];

impl Rule for GoogleMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override")
            || ast::owner(node).is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL)
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let test = TEST_ANNOTATIONS
            .iter()
            .any(|annotation| ast::has_annotation(node, annotation));
        let style = Style {
            words_in_underscores: test,
            consecutive_capitals: false,
        };
        let message = match (problem(name.text(), style), test) {
            (None, _) => return,
            (Some(Problem::Underscore), false) => format!(
                "method name `{}` has an underscore that is not between two digits",
                name.text()
            ),
            (Some(Problem::Underscore), true) => format!(
                "test method name `{}` has an underscore that is not between two letters or two digits",
                name.text()
            ),
            (Some(Problem::Format), false) => format!(
                "method name `{}` should be lower camel case: at least two characters, starting with a lower-case word, without consecutive capitals",
                name.text()
            ),
            (Some(Problem::Format), true) => format!(
                "each part of test method name `{}` should be lower camel case: at least two characters, starting with a lower-case word, without consecutive capitals",
                name.text()
            ),
        };
        out.push(Diagnostic::new(&METHOD_META, name.text_range(), message));
    }
}

// --- Fields -------------------------------------------------------------------------

/// The names of fields that are not constants are lower camel case:
/// `fieldName`, not `mFieldName`, `field_name` or `f`. An underscore is
/// only for numbers, as in `guava33_4_5`.
///
/// Static fields are not checked, since some of them are constants, and
/// neither are the fields of interfaces and annotation types, which all
/// are.
pub(crate) struct GoogleNonConstantFieldName;

static FIELD_META: RuleMeta = RuleMeta::new(
    "google-non-constant-field-name",
    "non-constant field names should be lower camel case, as the Google Java Style Guide has it",
)
.checkstyle("GoogleNonConstantFieldName")
.opt_in();

impl Rule for GoogleNonConstantFieldName {
    fn meta(&self) -> &'static RuleMeta {
        &FIELD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, STATIC_KW)
            || ast::owner(node).is_some_and(|owner| ast::is_interface(&owner))
        {
            return;
        }
        let style = Style {
            words_in_underscores: false,
            consecutive_capitals: true,
        };
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(name) = ast::name(&declarator) else {
                continue;
            };
            if problem(name.text(), style).is_some() {
                out.push(Diagnostic::new(
                    &FIELD_META,
                    name.text_range(),
                    format!(
                        "field name `{}` should be lower camel case: at least two characters, starting with a lower-case word, with underscores only between digits",
                        name.text()
                    ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGULAR: Style = Style {
        words_in_underscores: false,
        consecutive_capitals: false,
    };
    const TEST: Style = Style {
        words_in_underscores: true,
        consecutive_capitals: false,
    };

    #[test]
    fn regular_names() {
        for good in [
            "foo",
            "fooBar",
            "fa",
            "fooB",
            "isX",
            "f1",
            "foo12Bar",
            "guava33_4_5",
        ] {
            assert_eq!(problem(good, REGULAR), None, "{good}");
        }
        for bad in [
            "f",
            "fA",
            "mValue",
            "Foo",
            "parseXML",
            "foo$bar",
            "ab1_2c",
            "x86_64With",
        ] {
            assert_eq!(problem(bad, REGULAR), Some(Problem::Format), "{bad}");
        }
        for bad in ["foo_bar", "_foo", "foo_", "gradle_9_5_1", "foo__bar"] {
            assert_eq!(problem(bad, REGULAR), Some(Problem::Underscore), "{bad}");
        }
    }

    #[test]
    fn test_names() {
        for good in ["login_fails", "testLogin_failsGracefully12", "jdk17_0_1"] {
            assert_eq!(problem(good, TEST), None, "{good}");
        }
        for bad in ["a_b", "ab_c", "foo_Bar"] {
            assert_eq!(problem(bad, TEST), Some(Problem::Format), "{bad}");
        }
        for bad in ["test_1", "foo1_b", "_foo"] {
            assert_eq!(problem(bad, TEST), Some(Problem::Underscore), "{bad}");
        }
    }
}
