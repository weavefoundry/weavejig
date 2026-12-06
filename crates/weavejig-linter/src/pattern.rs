//! Regular expressions as configuration writes them.
//!
//! Patterns that come from a Checkstyle or PMD configuration are Java's,
//! and Java's regular expressions can look around: `(?!…)`, `(?<=…)`, and
//! refer back to a group. The `regex` crate deliberately cannot, in exchange
//! for matching in linear time. Most patterns need neither, so a [`Pattern`]
//! is a `regex` one when it can be and a backtracking one otherwise.

use std::ops::Range;
use std::sync::OnceLock;

/// A compiled regular expression.
#[derive(Debug, Clone)]
pub struct Pattern {
    source: String,
    engine: Engine,
    flags: Flags,
    /// The pattern anchored at both ends, made when it is first asked for.
    whole: OnceLock<Option<Engine>>,
}

#[derive(Debug, Clone)]
enum Engine {
    Linear(regex::Regex),
    Backtracking(Box<fancy_regex::Regex>),
}

/// How a pattern is read, beyond its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags {
    pub ignore_case: bool,
    /// `^` and `$` match at line breaks, not only at the ends of the text.
    pub multi_line: bool,
    /// `.` matches a line break too.
    pub dot_all: bool,
}

impl Flags {
    fn prefix(self) -> String {
        let mut letters = String::new();
        if self.ignore_case {
            letters.push('i');
        }
        if self.multi_line {
            letters.push('m');
        }
        if self.dot_all {
            letters.push('s');
        }
        if letters.is_empty() {
            letters
        } else {
            format!("(?{letters})")
        }
    }
}

impl Engine {
    /// The simpler engine if it can read `pattern`. The error is that
    /// engine's, which says more about a pattern that is simply mistyped.
    fn compile(pattern: &str) -> Result<Engine, String> {
        match regex::Regex::new(pattern) {
            Ok(regex) => Ok(Engine::Linear(regex)),
            Err(error) => match fancy_regex::Regex::new(pattern) {
                Ok(regex) => Ok(Engine::Backtracking(Box::new(regex))),
                Err(_) => Err(error.to_string()),
            },
        }
    }

    fn is_match(&self, text: &str) -> bool {
        match self {
            Engine::Linear(regex) => regex.is_match(text),
            // An error is the backtracking limit: a pattern that gave up is
            // one that did not match.
            Engine::Backtracking(regex) => regex.is_match(text).unwrap_or(false),
        }
    }
}

impl Pattern {
    /// Compiles `pattern`. The error is the one of the simpler engine, which
    /// says more about a pattern that is simply mistyped.
    pub fn new(pattern: &str) -> Result<Pattern, String> {
        Pattern::with_flags(pattern, Flags::default())
    }

    pub fn with_flags(pattern: &str, flags: Flags) -> Result<Pattern, String> {
        let translated = from_java(pattern);
        let whole = format!("{}{translated}", flags.prefix());
        Ok(Pattern {
            source: pattern.to_string(),
            engine: Engine::compile(&whole)?,
            flags,
            whole: OnceLock::new(),
        })
    }

    /// Whether the pattern matches all of `text`, as Java's `matches`
    /// has it: not merely somewhere in it.
    pub fn matches_whole(&self, text: &str) -> bool {
        let whole = self.whole.get_or_init(|| {
            let anchored = format!(
                r"{}\A(?:{})\z",
                self.flags.prefix(),
                from_java(&self.source)
            );
            Engine::compile(&anchored).ok()
        });
        whole.as_ref().is_some_and(|engine| engine.is_match(text))
    }

    /// The pattern as it was written.
    pub fn as_str(&self) -> &str {
        &self.source
    }

    /// Whether the pattern matches somewhere in `text`.
    pub fn is_match(&self, text: &str) -> bool {
        self.engine.is_match(text)
    }

    /// The first match in `text`, as a range of bytes.
    pub fn find(&self, text: &str) -> Option<Range<usize>> {
        self.find_at(text, 0)
    }

    /// The first match in `text` that starts at or after `start`. The text
    /// before `start` is still there for the pattern to look back at.
    pub fn find_at(&self, text: &str, start: usize) -> Option<Range<usize>> {
        if start > text.len() {
            return None;
        }
        match &self.engine {
            Engine::Linear(regex) => regex.find_at(text, start).map(|found| found.range()),
            Engine::Backtracking(regex) => regex
                .find_from_pos(text, start)
                .ok()
                .flatten()
                .map(|found| found.range()),
        }
    }

    /// Every match in `text` after the one before it, as ranges of bytes.
    pub fn find_all(&self, text: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(range) = self.find_at(text, from) {
            from = if range.is_empty() {
                // Step over one character, so that an empty match is not
                // found again.
                match text[range.end..].chars().next() {
                    Some(c) => range.end + c.len_utf8(),
                    None => {
                        found.push(range);
                        break;
                    }
                }
            } else {
                range.end
            };
            found.push(range);
        }
        found
    }

    /// The groups of the first match in `text`: the whole match first, then
    /// each group, `None` for one that took no part.
    pub fn captures(&self, text: &str) -> Option<Vec<Option<String>>> {
        match &self.engine {
            Engine::Linear(regex) => regex.captures(text).map(|captures| {
                captures
                    .iter()
                    .map(|group| group.map(|group| group.as_str().to_string()))
                    .collect()
            }),
            Engine::Backtracking(regex) => regex.captures(text).ok().flatten().map(|captures| {
                captures
                    .iter()
                    .map(|group| group.map(|group| group.as_str().to_string()))
                    .collect()
            }),
        }
    }
}

/// Rewrites what Java spells differently. Everything else the two dialects
/// share is left alone.
fn from_java(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            // The end of the text, but for a final line break.
            Some('Z') => out.push_str(r"(?:\n?\z)"),
            // Horizontal white space.
            Some('h') => out
                .push_str(r"[ \t\x{A0}\x{1680}\x{180e}\x{2000}-\x{200a}\x{202f}\x{205f}\x{3000}]"),
            // A line break of any kind.
            Some('R') => out.push_str(r"(?:\r\n|[\n\x0B\x0C\r\x{85}\x{2028}\x{2029}])"),
            // Java's classes of word characters, digits and white space
            // are ASCII's; a class within a class is one both dialects
            // read.
            Some('w') => out.push_str("[A-Za-z0-9_]"),
            Some('W') => out.push_str("[^A-Za-z0-9_]"),
            Some('d') => out.push_str("[0-9]"),
            Some('D') => out.push_str("[^0-9]"),
            Some('s') => out.push_str(r"[ \t\n\x0B\f\r]"),
            Some('S') => out.push_str(r"[^ \t\n\x0B\f\r]"),
            // An escape, `\e`.
            Some('e') => out.push_str(r"\x1B"),
            // `\Q` to `\E`, or to the end: what is between is meant as it
            // is written.
            Some('Q') => {
                let mut quoted = String::new();
                while let Some(inner) = chars.next() {
                    if inner == '\\' && chars.peek() == Some(&'E') {
                        chars.next();
                        break;
                    }
                    quoted.push(inner);
                }
                out.push_str(&regex::escape(&quoted));
            }
            Some(letter @ ('p' | 'P')) if chars.peek() == Some(&'{') => {
                let mut name = String::new();
                chars.next();
                for inner in chars.by_ref() {
                    if inner == '}' {
                        break;
                    }
                    name.push(inner);
                }
                out.push_str(&match (java_class(&name), letter) {
                    (Class::Named(name), 'p') => format!(r"\p{{{name}}}"),
                    (Class::Named(name), _) => format!(r"\P{{{name}}}"),
                    (Class::Set(set), 'p') => format!("[{set}]"),
                    (Class::Set(set), _) => format!("[^{set}]"),
                });
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

enum Class {
    /// A property Unicode has under this name.
    Named(String),
    /// The inside of a `[…]`.
    Set(&'static str),
}

/// A `\p{…}` class. Java's POSIX classes are ASCII only, and its `java…`
/// ones have Unicode names of their own.
fn java_class(name: &str) -> Class {
    let named = |name: &str| Class::Named(name.to_string());
    match name {
        "Lower" => Class::Set("a-z"),
        "Upper" => Class::Set("A-Z"),
        "Alpha" => Class::Set("a-zA-Z"),
        "Digit" => Class::Set("0-9"),
        "Alnum" => Class::Set("a-zA-Z0-9"),
        "Punct" => Class::Set(r##"!-/:-@\[-`{-~"##),
        "Graph" => Class::Set("!-~"),
        "Print" => Class::Set(" -~"),
        "Blank" => Class::Set(r" \t"),
        "Cntrl" => Class::Set(r"\x00-\x1F\x7F"),
        "XDigit" => Class::Set("0-9a-fA-F"),
        "Space" => Class::Set(r" \t\n\x0B\x0C\r"),
        "ASCII" => Class::Set(r"\x00-\x7F"),
        "javaLowerCase" | "IsLowercase" => named("Lowercase"),
        "javaUpperCase" | "IsUppercase" => named("Uppercase"),
        "javaWhitespace" | "IsWhite_Space" => named("White_Space"),
        "javaLetter" | "IsAlphabetic" => named("Alphabetic"),
        "javaDigit" | "IsDigit" => named("Nd"),
        "IsPunctuation" => named("P"),
        "javaLetterOrDigit" => Class::Set(r"\p{Alphabetic}\p{Nd}"),
        "javaJavaIdentifierStart" => Class::Set(r"\p{Alphabetic}\p{Sc}\p{Pc}"),
        "javaJavaIdentifierPart" => Class::Set(r"\p{Alphabetic}\p{Sc}\p{Pc}\p{Nd}\p{Mn}"),
        other => named(
            other
                .strip_prefix("Is")
                .or_else(|| other.strip_prefix("In"))
                .unwrap_or(other),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_patterns_use_the_linear_engine() {
        let pattern = Pattern::new(r"^[a-z]+\d$").unwrap();
        assert!(matches!(pattern.engine, Engine::Linear(_)));
        assert!(pattern.is_match("abc1"));
        assert!(!pattern.is_match("abc"));
        assert_eq!(pattern.as_str(), r"^[a-z]+\d$");
    }

    #[test]
    fn look_around_and_back_references_are_understood() {
        let ahead = Pattern::new(r"^(?!log$)[a-z]+$").unwrap();
        assert!(matches!(ahead.engine, Engine::Backtracking(_)));
        assert!(ahead.is_match("logger"));
        assert!(!ahead.is_match("log"));
        let behind = Pattern::new(r"(?<!\.)println").unwrap();
        assert_eq!(behind.find("a.println println"), Some(10..17));
        let back = Pattern::new(r"\b(\w+) \1\b").unwrap();
        assert_eq!(back.find("it is is so"), Some(3..8));
    }

    #[test]
    fn a_pattern_neither_engine_takes_is_an_error() {
        assert!(Pattern::new("(unclosed").is_err());
        assert!(Pattern::new("[a-").is_err());
    }

    #[test]
    fn flags_are_part_of_the_pattern() {
        let flags = Flags {
            ignore_case: true,
            ..Flags::default()
        };
        assert!(
            Pattern::with_flags("todo", flags)
                .unwrap()
                .is_match("// TODO")
        );
        assert!(!Pattern::new("todo").unwrap().is_match("// TODO"));
        let lines = Flags {
            multi_line: true,
            ..Flags::default()
        };
        assert_eq!(
            Pattern::with_flags("^b$", lines).unwrap().find("a\nb\nc"),
            Some(2..3)
        );
    }

    #[test]
    fn every_match_is_found_once() {
        let pattern = Pattern::new("a*").unwrap();
        assert_eq!(pattern.find_all("baab"), vec![0..0, 1..3, 3..3, 4..4]);
        let word = Pattern::new(r"\w+").unwrap();
        assert_eq!(word.find_all("ab cd"), vec![0..2, 3..5]);
    }

    #[test]
    fn a_match_can_start_after_a_position_and_still_look_back() {
        let pattern = Pattern::new(r"(?<=a)b").unwrap();
        assert_eq!(pattern.find_at("ab ab", 2), Some(4..5));
        assert_eq!(pattern.find_at("ab", 1), Some(1..2));
    }

    #[test]
    fn what_only_java_spells_is_translated() {
        assert!(
            Pattern::new(r"^\p{javaLowerCase}+$")
                .unwrap()
                .is_match("abc")
        );
        assert!(!Pattern::new(r"^\p{Upper}+$").unwrap().is_match("abc"));
        assert!(Pattern::new(r"^\P{Upper}+$").unwrap().is_match("abc"));
        assert!(Pattern::new(r"^[\p{Punct}x]+$").unwrap().is_match("x!~["));
        assert!(Pattern::new(r"a\h+b").unwrap().is_match("a \tb"));
        assert!(Pattern::new(r"end\Z").unwrap().is_match("the end\n"));
        assert!(Pattern::new(r"^\p{Alnum}+$").unwrap().is_match("a1"));
    }

    #[test]
    fn groups_are_given_as_text() {
        let pattern = Pattern::new(r"(\w+)=(\d+)?").unwrap();
        assert_eq!(
            pattern.captures("x= "),
            Some(vec![Some("x=".to_string()), Some("x".to_string()), None])
        );
    }
}
