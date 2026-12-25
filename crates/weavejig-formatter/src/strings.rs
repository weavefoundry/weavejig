//! Long string literals.
//!
//! google-java-format re-splits a string literal that runs past the line
//! width into a concatenation of shorter literals, one per line:
//!
//! ```text
//!     foo(
//!         "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt"
//!             + " ut labore et dolore magna aliqua.");
//! ```
//!
//! It does this to the formatted text, after layout: the new lines get their
//! own indentation and nothing else on the page moves. [`reflow`] does the
//! same. The rules, as observed:
//!
//! - A *run* is a maximal sequence of string literals joined by `+`, or a
//!   lone string literal; a comment between two literals ends a run. A run
//!   is rewritten when one of its literals is on a line longer than the
//!   width, and its literals are first merged into one.
//! - The text breaks before whitespace or a `\t`, which starts the next piece, and
//!   after the last of one or more `\n` or `\r` escapes. Each piece takes as
//!   many words as fit. A piece shorter than five characters is never broken
//!   off; a word that does not fit anywhere runs past the width.
//! - It also breaks where one of the merged literals started, if that literal
//!   has nowhere to break itself.
//! - The last piece must fit together with whatever follows the run on its
//!   line (`);`, say). When all that is left of the text would fit on a line,
//!   the lines from there on are shorter by as much. This happens again at
//!   each further line, which only shows if what follows is long.

//! - The first piece stays where the run started. The `+` of each further
//!   piece goes where the piece then lines up with the first, or four
//!   columns to the right of the run if it starts its expression.
//! - A literal whose meaning would change is left alone: the receiver of a
//!   method call or field access, a cast's operand, and the like.

use std::collections::HashMap;
use std::ops::Range;

use crate::width::width;
use weavejig_syntax::{
    SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, first_token, last_token, parse,
    significant_children,
};

/// The shortest piece that is broken off at a space.
const MIN_PIECE: usize = 5;

/// A maximal sequence of string literals joined by `+`: consecutive operands
/// of one additive chain, or a lone string literal.
pub(crate) struct Run {
    pub(crate) literals: Vec<SyntaxToken>,
    /// Whether the run can be replaced by another concatenation of literals
    /// with the same value without changing what the code means. It cannot
    /// when it is the operand of something that binds tighter than `+`.
    pub(crate) splittable: bool,
    /// Whether a `+` comes before the run: it is not the first operand.
    pub(crate) after_plus: bool,
}

/// The token of a string literal expression.
fn string_literal(node: &SyntaxNode) -> Option<SyntaxToken> {
    if node.kind() != LITERAL {
        return None;
    }
    let mut children = significant_children(node);
    let token = children.next()?.into_token()?;
    (token.kind() == STRING_LITERAL && children.next().is_none()).then_some(token)
}

/// The operator of a `+` or `-` expression.
fn additive_operator(node: &SyntaxNode) -> Option<SyntaxToken> {
    if node.kind() != BINARY_EXPR {
        return None;
    }
    significant_children(node)
        .filter_map(|element| element.into_token())
        .find(|token| matches!(token.kind(), PLUS | MINUS))
}

/// Whether a lone string literal that is a child of `parent` may become a
/// concatenation.
fn splittable_in(parent: &SyntaxNode) -> bool {
    !matches!(
        parent.kind(),
        FIELD_ACCESS
            | METHOD_CALL
            | METHOD_REF
            | ARRAY_ACCESS
            | PREFIX_EXPR
            | POSTFIX_EXPR
            | CAST_EXPR
            | BINARY_EXPR
            | INSTANCEOF_EXPR
            | ERROR
    )
}

/// Every run of string literals in the tree, in no particular order.
pub(crate) fn runs(root: &SyntaxNode) -> Vec<Run> {
    let mut runs = Vec::new();
    for node in root.descendants() {
        if let Some(literal) = string_literal(&node) {
            let parent = node.parent();
            if parent
                .as_ref()
                .is_some_and(|parent| additive_operator(parent).is_some())
            {
                continue; // Part of a chain, handled at the chain's top.
            }
            runs.push(Run {
                literals: vec![literal],
                splittable: parent.is_none_or(|parent| splittable_in(&parent)),
                after_plus: false,
            });
        } else if additive_operator(&node).is_some() {
            let continues_chain = node.parent().is_some_and(|parent| {
                additive_operator(&parent).is_some()
                    && parent.first_child().is_some_and(|left| left == node)
            });
            if !continues_chain {
                chain_runs(&node, &mut runs);
            }
        }
    }
    runs
}

/// The runs among the operands of the additive chain whose top is `top`.
fn chain_runs(top: &SyntaxNode, runs: &mut Vec<Run>) {
    // Walk down the left spine; the chain is `operands` joined by `operators`.
    let mut tail = Vec::new();
    let mut current = top.clone();
    let first = loop {
        let (Some(left), Some(operator), Some(right)) = (
            current.first_child(),
            additive_operator(&current),
            current.last_child(),
        ) else {
            return;
        };
        tail.push((operator, right));
        if additive_operator(&left).is_some() {
            current = left;
        } else {
            break left;
        }
    };
    let mut operands = vec![first];
    let mut operators = Vec::new();
    for (operator, operand) in tail.into_iter().rev() {
        operators.push(operator);
        operands.push(operand);
    }

    let mut i = 0;
    while i < operands.len() {
        // A literal after `-` is not joined to anything.
        let joined = i == 0 || operators[i - 1].kind() == PLUS;
        let Some(literal) = string_literal(&operands[i]).filter(|_| joined) else {
            i += 1;
            continue;
        };
        let mut literals = vec![literal];
        let mut j = i + 1;
        while j < operands.len() && operators[j - 1].kind() == PLUS {
            let Some(literal) = string_literal(&operands[j]) else {
                break;
            };
            literals.push(literal);
            j += 1;
        }
        runs.push(Run {
            literals,
            splittable: operators.get(j - 1).is_none_or(|op| op.kind() == PLUS),
            after_plus: i > 0,
        });
        i = j;
    }
}

/// The text between a string literal's quotes.
pub(crate) fn content(literal: &str) -> Option<&str> {
    literal
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
}

/// The UTF-16 code units that the content of a string literal stands for,
/// or `None` if it contains an invalid escape (JLS §3.3, §3.10.7).
pub(crate) fn value(content: &str) -> Option<Vec<u16>> {
    // Unicode escapes come first. A backslash can start one only if an even
    // number of backslashes precede it.
    let raw: Vec<char> = content.chars().collect();
    let mut units = Vec::with_capacity(raw.len());
    let mut backslashes = 0;
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == '\\' && backslashes % 2 == 0 && raw.get(i + 1) == Some(&'u') {
            let mut j = i + 1;
            while raw.get(j) == Some(&'u') {
                j += 1;
            }
            let hex: String = raw.get(j..j + 4)?.iter().collect();
            units.push(u16::from_str_radix(&hex, 16).ok()?);
            backslashes = 0;
            i = j + 4;
            continue;
        }
        backslashes = if raw[i] == '\\' { backslashes + 1 } else { 0 };
        let mut buffer = [0; 2];
        units.extend_from_slice(raw[i].encode_utf16(&mut buffer));
        i += 1;
    }

    let mut value = Vec::with_capacity(units.len());
    let mut i = 0;
    let is_octal = |unit: Option<&u16>| unit.is_some_and(|&unit| (u('0')..=u('7')).contains(&unit));
    while i < units.len() {
        if units[i] != u('\\') {
            value.push(units[i]);
            i += 1;
            continue;
        }
        let escape = *units.get(i + 1)?;
        i += 2;
        let unit = match char::from_u32(u32::from(escape))? {
            'b' => 8,
            't' => 9,
            'n' => 10,
            'f' => 12,
            'r' => 13,
            's' => 32,
            '"' => 34,
            '\'' => 39,
            '\\' => 92,
            '0'..='7' => {
                let max_digits = if escape <= u('3') { 3 } else { 2 };
                let mut code = escape - u('0');
                let mut digits = 1;
                while digits < max_digits && is_octal(units.get(i)) {
                    code = code * 8 + (units[i] - u('0'));
                    i += 1;
                    digits += 1;
                }
                code
            }
            _ => return None,
        };
        value.push(unit);
    }
    Some(value)
}

fn u(c: char) -> u16 {
    c as u16
}

/// The value of several literal contents concatenated.
fn concat_value<'a>(contents: impl IntoIterator<Item = &'a str>) -> Option<Vec<u16>> {
    let mut all = Vec::new();
    for content in contents {
        all.extend(value(content)?);
    }
    Some(all)
}

/// The length in bytes of the character or escape sequence that starts
/// `rest`.
fn atom_len(rest: &str) -> usize {
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return 0;
    };
    if first != '\\' {
        return first.len_utf8();
    }
    match chars.next() {
        Some('u') => {
            let us = rest[1..].bytes().take_while(|&b| b == b'u').count();
            (1 + us + 4).min(rest.len())
        }
        Some(d @ '0'..='7') => {
            let max_digits = if d <= '3' { 3 } else { 2 };
            1 + rest[1..]
                .bytes()
                .take(max_digits)
                .take_while(|b| (b'0'..=b'7').contains(b))
                .count()
        }
        Some(c) => 1 + c.len_utf8(),
        None => 1,
    }
}

/// A word of a string being split: where it is in the text, how wide it is,
/// and whether the string must break after it.
#[derive(Default)]
struct Word {
    start: usize,
    end: usize,
    width: usize,
    hard_break: bool,
}

/// Cuts the content of a string into words. A new word starts at every space
/// and tab, and after the last of one or more `\n` or `\r` escapes.
///
/// `boundaries` are where the literals merged into `content` started. Each of
/// them ends a series of line breaks, and starts a new word if the literal is
/// a single word itself.
fn words(content: &str, boundaries: &[usize]) -> Vec<Word> {
    let is_space = |atom: &str| atom == "\\t" || atom.starts_with(char::is_whitespace);
    let is_line_break = |atom: &str| matches!(atom, "\\n" | "\\r");
    let mut words: Vec<Word> = Vec::new();
    let mut word = Word::default();
    let mut starts = boundaries.iter().copied().peekable();
    while let Some(start) = starts.next() {
        let literal = &content[start..starts.peek().copied().unwrap_or(content.len())];
        let mut atoms = atoms(literal).peekable();
        let is_word = !atoms
            .clone()
            .any(|(_, atom)| is_space(atom) || is_line_break(atom));
        while let Some((offset, atom)) = atoms.next() {
            let at = start + offset;
            if at > word.start && (is_space(atom) || (is_word && offset == 0)) {
                word.end = at;
                // At the end of a word, an escaped backslash and an `n` pass
                // for a line break: `\\n`.
                let text = &content[word.start..at];
                word.hard_break = text.ends_with("\\n") || text.ends_with("\\r");
                words.push(std::mem::take(&mut word));
                word.start = at;
            }
            word.width += width(atom);
            if is_line_break(atom) && !atoms.peek().is_some_and(|(_, next)| is_line_break(next)) {
                word.end = at + atom.len();
                word.hard_break = true;
                let next = word.end;
                words.push(std::mem::take(&mut word));
                word.start = next;
            }
        }
    }
    if word.width > 0 {
        word.end = content.len();
        words.push(word);
    }
    words
}

/// The characters and escapes in the content of a string literal, with
/// their offsets.
fn atoms(content: &str) -> impl Iterator<Item = (usize, &str)> + Clone {
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at;
        let rest = &content[start..];
        at += (!rest.is_empty()).then(|| atom_len(rest))?;
        Some((start, &content[start..at]))
    })
}

/// The columns a run of literals is split for: where the first piece
/// starts, where the others start, and how much follows the last.
#[derive(Clone, Copy)]
struct Columns {
    first: usize,
    rest: usize,
    trailing: usize,
}

/// Splits `content` into pieces for `columns`, between [`words`].
fn split<'a>(
    content: &'a str,
    boundaries: &[usize],
    columns: &Columns,
    width: usize,
) -> Vec<&'a str> {
    let words = words(content, boundaries);
    let mut pieces = Vec::new();
    let mut column = columns.first;
    let mut limit = width;
    let mut i = 0;

    while i < words.len() {
        let segment_end = words[i..]
            .iter()
            .position(|word| word.hard_break)
            .map_or(words.len(), |k| i + k + 1);

        // Two columns for the quotes.
        let remaining = 2 + words[i..].iter().map(|word| word.width).sum::<usize>();
        if column + remaining <= limit {
            limit = limit.saturating_sub(columns.trailing);
        }
        let start = words[i].start;
        let mut end = start;
        let mut len = 0;
        while i < segment_end {
            let word = &words[i];

            // A piece too short to break off takes the next word anyway.
            if column + 2 + len + word.width > limit && len >= MIN_PIECE {
                break;
            }
            len += word.width;
            end = word.end;
            i += 1;
        }
        pieces.push(&content[start..end]);
        column = columns.rest;
    }
    pieces
}

/// Byte offsets of the lines of `text` that are wider than `line_width`.
fn long_lines(text: &str, line_width: usize) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if width(body) > line_width {
            lines.push((start, start + body.len()));
        }
        start += line.len();
    }
    lines
}

/// The column of byte offset `offset` in `text`.
fn column(text: &str, offset: usize) -> usize {
    let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    width(&text[line_start..offset])
}

/// Text with its long strings split.
pub(crate) struct Reflowed {
    pub(crate) text: String,
    /// Where the statements that had a string split in them were before.
    pub(crate) statements: Vec<Range<usize>>,
}

/// `formatted` with every long string literal split as google-java-format
/// splits it, or `None` if nothing changes.
pub(crate) fn reflow(formatted: &str, line_width: usize) -> Option<Reflowed> {
    let long = long_lines(formatted, line_width);
    if !long
        .iter()
        .any(|&(start, end)| formatted[start..end].contains('"'))
    {
        return None;
    }
    let on_long_line = |offset: usize| {
        long.binary_search_by(|&(start, end)| {
            if end < offset {
                std::cmp::Ordering::Less
            } else if start > offset {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
    };

    let parse = parse(formatted);
    if !parse.is_ok() {
        return None;
    }
    let mut edits = Vec::new();
    let mut statements = Vec::new();
    let root = parse.syntax();
    for run in runs(&root) {
        if !run.splittable {
            continue;
        }
        for run in without_comments(run) {
            let long = run
                .literals
                .iter()
                .any(|literal| on_long_line(usize::from(literal.text_range().start())));
            if long && let Some(edit) = reflow_run(formatted, &run, line_width) {
                edits.push(edit);
                if let Some(first) = run.literals.first() {
                    statements.extend(statement_of(first));
                }
            }
        }
    }
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|&(start, _, _)| start);

    let mut out = String::with_capacity(formatted.len() + edits.len() * 16);
    let mut done = 0;

    for (i, (start, end, replacement)) in edits.into_iter().enumerate() {
        // Each edit was worked out from the columns of `formatted`. A run
        // that starts on the line where the previous edit ended has moved,
        // so it is left as it is rather than split for the wrong columns.
        if i > 0 && !formatted[done..start].contains('\n') {
            continue;
        }
        out.push_str(&formatted[done..start]);
        out.push_str(&replacement);
        done = end;
    }
    out.push_str(&formatted[done..]);
    statements.sort_by_key(|range: &TextRange| (range.start(), range.end()));
    statements.dedup();
    Some(Reflowed {
        text: out,
        statements: statements.into_iter().map(Range::from).collect(),
    })
}

/// The statement or member with a rewritten literal in it, as far as
/// google-java-format lays it out again: a statement around a lambda, an
/// anonymous class or a `switch` that has a value goes with all of that, but
/// `if (a) {..}` or a class only with the part the literal is in.
fn statement_of(literal: &SyntaxToken) -> Option<TextRange> {
    let mut statement = None;
    let mut inner = None;
    for node in literal.parent_ancestors() {
        let parent = node.parent()?.kind();
        if matches!(node.kind(), LAMBDA_EXPR | NEW_EXPR | SWITCH_EXPR) {
            statement = None;
        } else if statement.is_none()
            && matches!(parent, BLOCK | CLASS_BODY | SWITCH_GROUP | SWITCH_RULE)
        {
            let has_body = node
                .children()
                .any(|child| matches!(child.kind(), BLOCK | CLASS_BODY | SWITCH_BLOCK));
            let end = match &inner {
                Some(inner) if has_body => inner,
                _ => &node,
            };
            statement = Some(TextRange::new(
                first_token(&node)?.text_range().start(),
                last_token(end)?.text_range().end(),
            ));
        }
        if parent == COMPILATION_UNIT {
            break;
        }
        inner = Some(node);
    }
    statement
}

/// `run` cut wherever a comment lies between two of its literals: the
/// comment stays, and the literals on either side are split apart.
fn without_comments(run: Run) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut current = Run {
        literals: Vec::new(),
        splittable: run.splittable,
        after_plus: run.after_plus,
    };
    for literal in run.literals {
        if let Some(previous) = current.literals.last() {
            let mut commented = false;
            let mut token = previous.next_token();
            while let Some(t) = token.filter(|t| *t != literal) {
                commented |= t.kind().is_comment();

                token = t.next_token();
            }
            if commented {
                let done = std::mem::replace(
                    &mut current,
                    Run {
                        literals: Vec::new(),
                        splittable: run.splittable,
                        after_plus: true,
                    },
                );
                runs.push(done);
            }
        }
        current.literals.push(literal);
    }
    runs.push(current);
    runs
}

/// The replacement for one run: its byte range and new text.
fn reflow_run(text: &str, run: &Run, line_width: usize) -> Option<(usize, usize, String)> {
    let (first, last) = (run.literals.first()?, run.literals.last()?);
    let contents: Vec<&str> = run
        .literals
        .iter()
        .map(|literal| content(literal.text()))
        .collect::<Option<_>>()?;
    let merged = contents.concat();
    let boundaries: Vec<usize> = contents
        .iter()
        .scan(0, |end, content| {
            *end += content.len();
            Some(*end - content.len())
        })
        .collect();
    let expected = concat_value(contents.iter().copied())?;
    if value(&merged)? != expected {
        return None; // Merging would join escapes, as in `"\1" + "2"`.
    }

    let start = usize::from(first.text_range().start());
    let end = usize::from(last.text_range().end());
    let first_column = column(text, start);
    let plus_column = if run.after_plus {
        first_column.saturating_sub("+ ".len())
    } else {
        first_column + 4
    };
    let line_end = text[end..].find('\n').map_or(text.len(), |i| end + i);
    let trailing = width(text[end..line_end].trim_end_matches('\r'));

    let columns = Columns {
        first: first_column,
        rest: plus_column + 2,
        trailing,
    };
    let pieces = split(&merged, &boundaries, &columns, line_width);
    if pieces.is_empty() || concat_value(pieces.iter().copied())? != expected {
        return None;
    }
    let mut replacement = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        if i > 0 {
            replacement.push('\n');
            replacement.extend(std::iter::repeat_n(' ', plus_column));
            replacement.push_str("+ ");
        }
        replacement.push('"');
        replacement.push_str(piece);
        replacement.push('"');
    }
    Some((start, end, replacement))
}

/// For the safety check: each run's first offset, mapped to its end offset
/// and a token that stands for the whole run. Two runs get the same token
/// exactly when their literals spell the same text between the quotes once
/// joined, and so also have the same value.
pub(crate) fn run_tokens(root: &SyntaxNode) -> HashMap<TextSize, (TextSize, String)> {
    let mut tokens = HashMap::new();
    for run in runs(root) {
        let (Some(first), Some(last)) = (run.literals.first(), run.literals.last()) else {
            continue;
        };
        let contents: Option<Vec<&str>> = run
            .literals
            .iter()
            .map(|literal| content(literal.text()))
            .collect();
        let token = match contents {
            Some(contents) => format!(
                "\"{}\" {:?}",
                contents.concat(),
                concat_value(contents.iter().copied())
            ),
            None => run
                .literals
                .iter()
                .map(|literal| literal.text())
                .collect::<Vec<_>>()
                .join(" + "),
        };
        tokens.insert(first.text_range().start(), (last.text_range().end(), token));
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(content: &str, first: usize, rest: usize, trailing: usize) -> Vec<&str> {
        let columns = Columns {
            first,
            rest,
            trailing,
        };
        split(content, &[0], &columns, 100)
    }

    #[test]
    fn values() {
        let utf16 = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        assert_eq!(value(r"a\tb\n"), Some(utf16("a\tb\n")));
        assert_eq!(value(r"\1"), Some(vec![1]));
        assert_eq!(value(r"\12"), Some(vec![10]));
        assert_eq!(value(r"\400"), Some(vec![32, u('0')]));
        // Unicode escapes, spelled out so that nothing translates them here.
        let unicode = |hex: &str| format!("{}u{hex}", '\\');
        assert_eq!(
            value(&format!("{}{}", unicode("00e9"), unicode("u0041"))),
            Some(utf16("\u{e9}A"))
        );
        assert_eq!(
            value(&format!("\\{}", unicode("0041"))),
            Some(utf16(&format!("\\{}", &unicode("0041")[1..])))
        );
        assert_eq!(value(&format!("{}n", unicode("005c"))), Some(vec![10]));
        assert_eq!(value(r"\q"), None);
        assert_eq!(value("\u{1F600}"), Some(utf16("\u{1F600}")));
    }

    #[test]
    fn breaks_before_spaces_and_after_newlines() {
        let text = "ab ".repeat(40);
        let text = text.trim_end();
        assert_eq!(
            pieces(text, 8, 14, 2),
            [&text[..89], &text[89..]].as_slice()
        );
        assert_eq!(
            pieces(r"one\ntwo\n\nthree", 8, 14, 0),
            [r"one\n", r"two\n\n", "three"]
        );
        assert_eq!(
            pieces(r"one\r\ntwo\rthree", 8, 14, 0),
            [r"one\r\n", r"two\r", "three"]
        );
        assert!(pieces("", 8, 14, 0).is_empty());
        // Never between an escape's characters.
        let escaped = format!("{}\\\"{}", "a".repeat(88), " b");
        assert_eq!(pieces(&escaped, 8, 14, 0).len(), 2);
    }

    #[test]
    fn literals_that_are_one_word_may_stay_apart() {
        let split = |literals: &[&str]| {
            let merged = literals.concat();
            let starts: Vec<usize> = (0..literals.len())
                .map(|i| literals[..i].concat().len())
                .collect();
            let columns = Columns {
                first: 8,
                rest: 14,
                trailing: 2,
            };
            split(&merged, &starts, &columns, 100)
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let (words, long) = ("ab ".repeat(29) + "ab", "a".repeat(95));
        let (words, long) = (words.as_str(), long.as_str());
        assert_eq!(split(&[words, long]), [words, long]);
        assert_eq!(split(&[words, "<ul>", "cd"]), [words, "<ul>cd"]);
        // One that has a space holds on to the word before it.
        assert_eq!(split(&[words, "<ul>", "cd ef"]), [words, "<ul>cd ef"]);
        assert_eq!(
            split(&[words, "<ul>cd ef"]),
            [&words[..words.len() - 3], " ab<ul>cd ef"]
        );
        // Line breaks at the end of one do not go with those of the next.
        assert_eq!(split(&["ab\\n\\n", "\\n", "cd"]), ["ab\\n\\n", "\\n", "cd"]);
    }

    #[test]
    fn short_pieces_are_not_broken_off() {
        let long = "a".repeat(95);
        assert_eq!(pieces(&format!("abcd {long}"), 8, 14, 0).len(), 1);
        assert_eq!(pieces(&format!("abcde {long}"), 8, 14, 0).len(), 2);
    }

    #[test]
    fn a_run_after_a_split_on_the_same_line_is_left_alone() {
        let first = "ab ".repeat(30);
        let first = first.trim_end();
        let second = "cd ef gh ij kl mn";
        let text = format!(
            "class A {{\n  Object o = f(\"{first}\", \"{second}\");\n  Object p = g(\"{first}\");\n}}\n"
        );
        let out = reflow(&text, 100).unwrap().text;
        // The first run is split...
        assert!(!out.contains(&format!("f(\"{first}\"")), "{out}");
        // ...so the second, on the same line, keeps its text...
        assert!(out.contains(&format!(", \"{second}\");\n")), "{out}");
        // ...while a run on a later line is still split.
        assert!(!out.contains(&format!("g(\"{first}\");")), "{out}");
    }

    #[test]
    fn the_last_piece_leaves_room_for_what_follows() {
        let text = "ab ".repeat(30);
        let text = text.trim_end(); // Ends at column 99 from column 8.
        assert_eq!(pieces(text, 8, 14, 0), [text]);
        assert_eq!(pieces(text, 8, 14, 7).len(), 2);
        assert_eq!(pieces(text, 8, 14, 7)[0].len(), 83);
    }
}
