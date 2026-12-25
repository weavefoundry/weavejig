//! Java lexer. Lossless: the concatenated token texts reproduce the input.

use crate::{SyntaxError, SyntaxKind, SyntaxKind::*, TextRange, TextSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: SyntaxKind,
    pub len: TextSize,
}

/// Splits `text` into tokens, including whitespace and comments.
pub fn lex(text: &str) -> (Vec<Token>, Vec<SyntaxError>) {
    let mut lexer = Lexer {
        text,
        pos: 0,
        errors: Vec::new(),
    };
    let mut tokens = Vec::new();
    while lexer.pos < text.len() {
        let start = lexer.pos;
        let kind = lexer.next_kind();
        debug_assert!(lexer.pos > start, "lexer must make progress");
        tokens.push(Token {
            kind,
            len: TextSize::new((lexer.pos - start) as u32),
        });
    }
    (tokens, lexer.errors)
}

/// What some editors start a UTF-8 file with.
pub const BYTE_ORDER_MARK: char = '\u{feff}';

struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    errors: Vec<SyntaxError>,
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphabetic()
}

fn is_ident_part(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphanumeric()
}

impl Lexer<'_> {
    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn at(&self, s: &str) -> bool {
        self.text[self.pos..].starts_with(s)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn eat_while(&mut self, pred: impl Fn(char) -> bool) -> usize {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if !pred(c) {
                break;
            }
            self.pos += c.len_utf8();
        }
        self.pos - start
    }

    /// Lexes digits, with any underscores between them. `from` is where they
    /// start and `start` where the number does. Returns whether there are any.
    fn digits(&mut self, start: usize, from: usize, radix: u32) -> bool {
        self.eat_while(|c| c.is_digit(radix.max(10)) || c == '_');
        let text = &self.text[from..self.pos];
        let (any, underscore) = (
            !text.is_empty(),
            text.starts_with('_') || text.ends_with('_'),
        );
        let foreign = text.contains(|c: char| c != '_' && !c.is_digit(radix));
        if underscore {
            self.error(start, "illegal underscore");
        } else if foreign {
            self.error(start, "illegal digit in a binary number");
        }
        any
    }

    fn error(&mut self, start: usize, message: &str) {
        let range = TextRange::new(TextSize::new(start as u32), TextSize::new(self.pos as u32));
        self.errors.push(SyntaxError {
            message: message.to_string(),
            range,
        });
    }

    fn next_kind(&mut self) -> SyntaxKind {
        let start = self.pos;
        let c = self.bump().expect("caller checked for end of input");
        match c {
            // A byte-order mark is no part of the program. `javac` rejects
            // it, but editors on Windows write it and builds strip it.
            BYTE_ORDER_MARK if start == 0 => WHITESPACE,
            ' ' | '\t' | '\n' | '\r' | '\x0C' => {
                self.eat_while(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C'));
                WHITESPACE
            }
            '/' if self.eat('/') => {
                self.eat_while(|c| c != '\n' && c != '\r');
                LINE_COMMENT
            }
            '/' if self.eat('*') => {
                match self.text[self.pos..].find("*/") {
                    Some(end) => self.pos += end + 2,
                    None => {
                        self.pos = self.text.len();
                        self.error(start, "unterminated comment");
                    }
                }
                BLOCK_COMMENT
            }
            '"' => {
                if self.at("\"\"") {
                    self.pos += 2;
                    self.text_block(start)
                } else {
                    self.quoted(start, '"', "unterminated string literal");
                    STRING_LITERAL
                }
            }
            '\'' => {
                if self.peek() == Some('\'') {
                    self.pos += 1;
                    self.error(start, "empty character literal");
                } else {
                    self.quoted(start, '\'', "unterminated character literal");
                    self.check_char(start);
                }
                CHAR_LITERAL
            }
            '0'..='9' => self.number(start, c),
            '.' if self.peek().is_some_and(|c| c.is_ascii_digit()) => self.number(start, c),
            c if is_ident_start(c) => {
                self.eat_while(is_ident_part);
                SyntaxKind::from_keyword(&self.text[start..self.pos]).unwrap_or(IDENT)
            }
            _ => self.punctuation(start, c),
        }
    }

    /// After a `\`: takes `u005c`, with any number of `u`s, which makes the
    /// two a Unicode escape for a backslash, and says whether it was there.
    fn unicode_backslash(&mut self) -> bool {
        let rest = &self.text.as_bytes()[self.pos..];
        let us = rest.iter().take_while(|byte| **byte == b'u').count();
        let escaped = us > 0
            && rest
                .get(us..us + 4)
                .is_some_and(|digits| digits.eq_ignore_ascii_case(b"005c"));
        if escaped {
            self.pos += us + 4;
        }
        escaped
    }

    /// Lexes the rest of a string or character literal after its opening quote.
    fn quoted(&mut self, start: usize, quote: char, unterminated: &str) {
        loop {
            match self.peek() {
                None | Some('\n' | '\r') => {
                    self.error(start, unterminated);
                    return;
                }
                Some('\\') => {
                    let escape = self.pos;
                    self.pos += 1;
                    // `\u005c` is a backslash itself, and escapes what
                    // follows it: `'\u005c''` is `'\''`.
                    if self.unicode_backslash() && self.peek() == Some('\\') {
                        self.pos += 1;
                        self.unicode_backslash();
                    } else if !matches!(self.peek(), None | Some('\n' | '\r')) {
                        self.bump();
                        self.check_escape(escape);
                    }
                }
                Some(c) => {
                    self.pos += c.len_utf8();
                    if c == quote {
                        return;
                    }
                }
            }
        }
    }

    /// Reports the escape sequence that starts at `escape` and whose first
    /// character has just been taken if Java has no such sequence.
    fn check_escape(&mut self, escape: usize) {
        let known = "btnfrs\"'\\01234567";
        let rest = &self.text[escape + 1..];
        if rest.starts_with('u') {
            let digits = rest.trim_start_matches('u');
            if digits.len() < 4 || !digits.bytes().take(4).all(|b| b.is_ascii_hexdigit()) {
                self.error(escape, "illegal unicode escape");
            }
        } else if !rest.starts_with(|c| known.contains(c)) {
            self.error(escape, "illegal escape character");
        }
    }

    /// Reports a character literal, which starts at `start` and has just been
    /// taken, that holds more than one character.
    fn check_char(&mut self, start: usize) {
        let text = &self.text[start..self.pos];
        let Some(inner) = text[1..].strip_suffix('\'') else {
            return;
        };
        let one = match inner.strip_prefix('\\') {
            Some(escape) if escape.starts_with(|c: char| c.is_digit(8)) => {
                let most = if escape.starts_with(['0', '1', '2', '3']) {
                    3
                } else {
                    2
                };
                escape.len() <= most && escape.chars().all(|c| c.is_digit(8))
            }
            // Unicode escapes can stand for any part of an escape sequence.
            Some(escape) if escape.starts_with('u') => true,
            Some(escape) => escape.chars().count() == 1,
            None => inner.chars().map(char::len_utf16).sum::<usize>() == 1,
        };
        if !one {
            self.error(start, "unclosed character literal");
        }
    }

    /// Lexes the rest of a text block after its opening `"""`.
    fn text_block(&mut self, start: usize) -> SyntaxKind {
        while matches!(self.peek(), Some(' ' | '\t' | '\x0c')) {
            self.bump();
        }
        if matches!(self.peek(), Some(c) if c != '\n' && c != '\r') {
            self.error(start, "a text block starts on the line after its `\"\"\"`");
        }
        loop {
            if self.at("\"\"\"") {
                self.pos += 3;
                return TEXT_BLOCK;
            }
            match self.bump() {
                None => {
                    self.error(start, "unterminated text block");
                    return TEXT_BLOCK;
                }
                Some('\\') => {
                    let escape = self.pos - 1;
                    if !matches!(self.bump(), None | Some('\n' | '\r')) {
                        self.check_escape(escape);
                    }
                }
                Some(_) => {}
            }
        }
    }

    fn number(&mut self, start: usize, first: char) -> SyntaxKind {
        if first == '0' && matches!(self.peek(), Some('x' | 'X')) {
            self.pos += 1;
            let mut any = self.digits(start, self.pos, 16);
            let float = self.eat('.');
            if float {
                any |= self.digits(start, self.pos, 16);
            }
            if !any {
                self.error(start, "hexadecimal numbers must contain at least one digit");
            }
            if self.exponent(start, ['p', 'P']) {
                self.eat_any(['f', 'F', 'd', 'D']);
                return FLOAT_LITERAL;
            }
            if float {
                self.error(start, "malformed floating-point literal");
                return FLOAT_LITERAL;
            }
            self.eat_any(['l', 'L']);
            return INT_LITERAL;
        }

        if first == '0' && matches!(self.peek(), Some('b' | 'B')) {
            self.pos += 1;
            if !self.digits(start, self.pos, 2) {
                self.error(start, "binary numbers must contain at least one digit");
            }
            self.eat_any(['l', 'L']);
            return INT_LITERAL;
        }

        let mut float = first == '.';
        self.digits(start, start + usize::from(float), 10);
        if !float && self.eat('.') {
            self.digits(start, self.pos, 10);
            float = true;
        }
        float |= self.exponent(start, ['e', 'E']);
        let digits = start..self.pos;
        let single = matches!(self.peek(), Some('f' | 'F'));
        float |= self.eat_any(['f', 'F', 'd', 'D']);
        if float {
            self.check_float(start, &self.text[digits].replace('_', ""), single);
            return FLOAT_LITERAL;
        }
        self.eat_any(['l', 'L']);
        if first == '0' && self.text[digits].contains(['8', '9']) {
            self.error(start, "illegal digit in an octal number");
        }
        INT_LITERAL
    }

    fn eat_any<const N: usize>(&mut self, chars: [char; N]) -> bool {
        chars.into_iter().any(|c| self.eat(c))
    }

    /// Lexes the exponent of a floating-point number, if there is one.
    fn exponent(&mut self, start: usize, markers: [char; 2]) -> bool {
        if !self.eat_any(markers) {
            return false;
        }
        self.eat_any(['+', '-']);
        if !self.digits(start, self.pos, 10) {
            self.error(start, "malformed floating-point literal");
        }
        true
    }

    /// Reports a decimal floating-point number that rounds to infinity, or to
    /// zero when it is not zero.
    fn check_float(&mut self, start: usize, digits: &str, single: bool) {
        let value = if single {
            digits.parse::<f32>().map(f64::from)
        } else {
            digits.parse::<f64>()
        };
        let Ok(value) = value else {
            return;
        };
        let mantissa = digits.split(['e', 'E']).next().unwrap_or_default();
        if value.is_infinite() {
            self.error(start, "floating-point number too large");
        } else if value == 0.0 && mantissa.contains(|c| ('1'..='9').contains(&c)) {
            self.error(start, "floating-point number too small");
        }
    }

    fn punctuation(&mut self, start: usize, first: char) -> SyntaxKind {
        // `first` is already consumed; `rest` lists the continuations to try,
        // longest first.
        let mut pick = |rest: &[(&str, SyntaxKind)], otherwise: SyntaxKind| {
            for (suffix, kind) in rest {
                if self.at(suffix) {
                    self.pos += suffix.len();
                    return *kind;
                }
            }
            otherwise
        };
        match first {
            '(' => L_PAREN,
            ')' => R_PAREN,
            '{' => L_BRACE,
            '}' => R_BRACE,
            '[' => L_BRACK,
            ']' => R_BRACK,
            ';' => SEMI,
            ',' => COMMA,
            '@' => AT,
            '~' => TILDE,
            '?' => QUESTION,
            '.' => pick(&[("..", ELLIPSIS)], DOT),
            ':' => pick(&[(":", COLON_COLON)], COLON),
            '=' => pick(&[("=", EQ_EQ)], EQ),
            '!' => pick(&[("=", BANG_EQ)], BANG),
            '<' => pick(&[("<=", LT_LT_EQ), ("<", LT_LT), ("=", LT_EQ)], LT),
            '>' => pick(&[(">>=", GT_GT_GT_EQ), (">=", GT_GT_EQ), ("=", GT_EQ)], GT),
            '+' => pick(&[("+", PLUS_PLUS), ("=", PLUS_EQ)], PLUS),
            '-' => pick(&[("-", MINUS_MINUS), ("=", MINUS_EQ), (">", ARROW)], MINUS),
            '*' => pick(&[("=", STAR_EQ)], STAR),
            '/' => pick(&[("=", SLASH_EQ)], SLASH),
            '&' => pick(&[("&", AMP_AMP), ("=", AMP_EQ)], AMP),
            '|' => pick(&[("|", PIPE_PIPE), ("=", PIPE_EQ)], PIPE),
            '^' => pick(&[("=", CARET_EQ)], CARET),
            '%' => pick(&[("=", PERCENT_EQ)], PERCENT),
            // A trailing Ctrl-Z is permitted (and ignored) at the end of input.
            '\x1A' if self.pos == self.text.len() => WHITESPACE,
            _ => {
                self.error(
                    start,
                    &format!("illegal character: '{}'", first.escape_default()),
                );
                ERROR_TOKEN
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<SyntaxKind> {
        let (tokens, errors) = lex(text);
        assert!(
            errors.is_empty(),
            "unexpected errors for {text:?}: {errors:?}"
        );
        let total: u32 = tokens.iter().map(|t| u32::from(t.len)).sum();
        assert_eq!(total as usize, text.len());
        tokens
            .into_iter()
            .map(|t| t.kind)
            .filter(|k| !k.is_trivia())
            .collect()
    }

    #[test]
    fn words() {
        assert_eq!(
            kinds("class Foo $x _y var"),
            [CLASS_KW, IDENT, IDENT, IDENT, IDENT]
        );
        assert_eq!(kinds("true false null"), [TRUE_KW, FALSE_KW, NULL_KW]);
    }

    #[test]
    fn a_backslash_written_as_a_unicode_escape_escapes() {
        // `'\''`, `'\\'` and `'\n'`, with the backslash as `\u005c`.
        for literal in [r"'\u005c''", r"'\u005c\u005c'", r"'\uu005Cn'", r"'\u005c\'"] {
            assert_eq!(kinds(literal), [CHAR_LITERAL], "{literal}");
        }
        assert_eq!(
            kinds(r#""a\u005c"b" + "c\u005c\u005c""#),
            [STRING_LITERAL, PLUS, STRING_LITERAL]
        );
        // Another escape is not a backslash, and ends nothing.
        assert_eq!(kinds(r"'\u0041' 'a'"), [CHAR_LITERAL, CHAR_LITERAL]);
    }

    #[test]
    fn numbers() {
        for int in ["0", "42", "1_000", "0x1F", "0b1010", "017", "42L", "0xFFl"] {
            assert_eq!(kinds(int), [INT_LITERAL], "{int}");
        }
        for float in [
            "1.0", "1.", ".5", "1e10", "1.5e-3f", "2d", "0x1.8p3", "0x1p-2f", "1_0.0_1",
        ] {
            assert_eq!(kinds(float), [FLOAT_LITERAL], "{float}");
        }
        assert_eq!(kinds("x.5"), [IDENT, FLOAT_LITERAL]);
        assert_eq!(kinds("a...b"), [IDENT, ELLIPSIS, IDENT]);
    }

    #[test]
    fn strings_and_chars() {
        assert_eq!(
            kinds(r#""a\"b" 'c' '\'' '\\' 'A'"#),
            [
                STRING_LITERAL,
                CHAR_LITERAL,
                CHAR_LITERAL,
                CHAR_LITERAL,
                CHAR_LITERAL
            ]
        );
        assert_eq!(
            kinds("\"\" + \"\"\"\n  hi \\\"\"\" there\n  \"\"\""),
            [STRING_LITERAL, PLUS, TEXT_BLOCK]
        );
    }

    #[test]
    fn comments() {
        let (tokens, errors) = lex("a // one\n/* two\n */ b /** doc */");
        assert!(errors.is_empty());
        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            [
                IDENT,
                WHITESPACE,
                LINE_COMMENT,
                WHITESPACE,
                BLOCK_COMMENT,
                WHITESPACE,
                IDENT,
                WHITESPACE,
                BLOCK_COMMENT
            ]
        );
    }

    #[test]
    fn angle_brackets() {
        // Shifts are left as separate `>` tokens for the parser to join.
        assert_eq!(
            kinds("a >> b >>> c"),
            [IDENT, GT, GT, IDENT, GT, GT, GT, IDENT]
        );
        assert_eq!(
            kinds("a >>= b >>>= c >= d"),
            [IDENT, GT_GT_EQ, IDENT, GT_GT_GT_EQ, IDENT, GT_EQ, IDENT]
        );
        assert_eq!(
            kinds("a << b <<= c <= d"),
            [IDENT, LT_LT, IDENT, LT_LT_EQ, IDENT, LT_EQ, IDENT]
        );
    }

    #[test]
    fn operators() {
        assert_eq!(
            kinds("-> :: ++ -- && || != =="),
            [
                ARROW,
                COLON_COLON,
                PLUS_PLUS,
                MINUS_MINUS,
                AMP_AMP,
                PIPE_PIPE,
                BANG_EQ,
                EQ_EQ
            ]
        );
    }

    #[test]
    fn errors() {
        for bad in ["\"abc", "'a", "/* abc", "#", "\"\"\"abc", "0x", "''"] {
            let (tokens, errors) = lex(bad);
            assert!(!errors.is_empty(), "{bad}");
            let total: u32 = tokens.iter().map(|t| u32::from(t.len)).sum();
            assert_eq!(total as usize, bad.len());
        }
    }
}
