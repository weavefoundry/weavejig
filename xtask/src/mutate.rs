//! Breaks a Java file by one token, so that the parser can be scored on code
//! that is wrong.
//!
//! A corpus is nearly all valid, and a parser that accepted everything would
//! agree with `javac` on it. With one token dropped, doubled, traded with
//! the next or replaced by another of the file's, most files are no longer
//! Java, and some still are. The choice is seeded by the file's contents, so
//! a file is always broken the same way.

use weavejig_syntax::{LineIndex, TextSize, lex};

use crate::scramble::{Rng, fnv1a};

/// `text` with one token changed, and what was done to it. `None` for a file
/// without tokens to change.
pub fn mutate(text: &str) -> Option<(String, String)> {
    let (tokens, errors) = lex(text);
    if !errors.is_empty() {
        return None;
    }
    let mut pieces = Vec::new();
    let mut offset = 0;
    for token in &tokens {
        let end = offset + usize::from(token.len);
        if !token.kind.is_trivia() {
            pieces.push((offset, end));
        }
        offset = end;
    }
    if pieces.len() < 2 {
        return None;
    }
    let mut rng = Rng::new(fnv1a(text.as_bytes()) ^ 0x5bd1_e995);
    let at = rng.below(pieces.len() as u64 - 1) as usize;
    let other = rng.below(pieces.len() as u64) as usize;
    let piece = |i: usize| &text[pieces[i].0..pieces[i].1];
    let (start, end) = pieces[at];
    // Spaces keep what is put in from joining its neighbours.
    let (mut out, what) = (text[..start].to_string(), piece(at));
    let done = match rng.below(4) {
        0 => {
            out.push(' ');
            out.push_str(&text[end..]);
            format!("dropped `{what}`")
        }
        1 => {
            out.push_str(&format!("{what} {what}{}", &text[end..]));
            format!("doubled `{what}`")
        }
        2 => {
            let (next_start, next_end) = pieces[at + 1];
            let next = piece(at + 1);
            let between = &text[end..next_start];
            out.push_str(&format!(" {next} {between} {what} {}", &text[next_end..]));
            format!("traded `{what}` and `{next}`")
        }
        _ => {
            let by = piece(other);
            out.push_str(&format!(" {by} {}", &text[end..]));
            format!("replaced `{what}` by `{by}`")
        }
    };
    let place = LineIndex::new(text).line_col(text, TextSize::try_from(start).ok()?);
    Some((out, format!("{}:{}: {done}", place.line, place.column)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_token_changes_and_always_the_same() {
        let text = "class A {\n  int x = 1; // one\n}\n";
        let (mutated, what) = mutate(text).unwrap();
        assert_ne!(mutated, text);
        assert!(mutated.contains("// one"), "{what}: {mutated}");
        assert_eq!(mutate(text), Some((mutated, what)));
        assert_eq!(mutate("// nothing\n"), None);
    }
}
