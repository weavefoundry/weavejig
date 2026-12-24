//! The difference between two versions of a file, as edits of the first.

use similar::{DiffTag, TextDiff};
use weavejig_linter::Edit;
use weavejig_syntax::{TextRange, TextSize};

/// How many neighbouring differences can turn out to be one: something that
/// moved, which is gone in one place and there in another.
const MOST_IN_A_MOVE: usize = 16;

/// Whole lines of the old text and what to put in their place.
struct Hunk {
    /// Lines of the old text, counted from 0.
    lines: std::ops::Range<usize>,
    old: std::ops::Range<usize>,
    new: std::ops::Range<usize>,
}

fn hunks(old: &str, new: &str) -> Vec<Hunk> {
    let diff = TextDiff::from_lines(old, new);
    let offsets = |lines: &[&str]| {
        let mut offsets = vec![0];
        for line in lines {
            offsets.push(offsets[offsets.len() - 1] + line.len());
        }
        offsets
    };
    let old_offsets = offsets(diff.old_slices());
    let new_offsets = offsets(diff.new_slices());
    let mut hunks: Vec<Hunk> = Vec::new();
    for op in diff.ops() {
        if op.tag() == DiffTag::Equal {
            continue;
        }
        let same = pairs(
            &diff.old_slices()[op.old_range()],
            &diff.new_slices()[op.new_range()],
        );
        let (mut line, mut new_line) = (op.old_range().start, op.new_range().start);
        for (lines, new_lines) in same {
            let (end, new_end) = (line + lines, new_line + new_lines);
            hunks.push(Hunk {
                lines: line..end,
                old: old_offsets[line]..old_offsets[end],
                new: new_offsets[new_line]..new_offsets[new_end],
            });
            (line, new_line) = (end, new_end);
        }
    }
    hunks
}

/// Cuts lines, and those that replace them, into the smallest groups that
/// have the same text. Gives how many lines of each are in a group.
fn pairs(old: &[&str], new: &[&str]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let (mut from, mut new_from, mut i, mut j) = (0, 0, 0, 0);
    let (mut text, mut new_text) = (String::new(), String::new());
    let visible = |line: &str, text: &mut String| {
        text.extend(line.chars().filter(|c| !c.is_whitespace()));
    };
    while i < old.len() || j < new.len() {
        if j == new.len() || (i < old.len() && text.len() <= new_text.len()) {
            visible(old[i], &mut text);
            i += 1;
        } else {
            visible(new[j], &mut new_text);
            j += 1;
        }
        if text == new_text && i > from && j > new_from {
            pairs.push((i - from, j - new_from));
            (from, new_from) = (i, j);
            text.clear();
            new_text.clear();
        }
    }
    if from < i || new_from < j {
        pairs.push((i - from, j - new_from));
    }
    pairs
}

fn edit(hunk: &Hunk, new: &str) -> Edit {
    let offset = |offset: usize| TextSize::new(offset as u32);
    Edit::replace(
        TextRange::new(offset(hunk.old.start), offset(hunk.old.end)),
        &new[hunk.new.clone()],
    )
}

/// The edits, in order and apart from each other, that make `new` of `old`.
pub fn between(old: &str, new: &str) -> Vec<Edit> {
    hunks(old, new).iter().map(|hunk| edit(hunk, new)).collect()
}

/// Of the edits that make `new`, which is `old` with another layout, those
/// that change something from one of the given lines, counted from 1, to
/// another. What moved from
/// one place to another is changed in both or in neither.
pub fn layout_edits(old: &str, new: &str, lines: &[(u32, u32)]) -> Vec<Edit> {
    let hunks = hunks(old, new);
    let mut edits = Vec::new();
    let mut rest = &hunks[..];
    while !rest.is_empty() {
        let together = (1..=rest.len().min(MOST_IN_A_MOVE))
            .find(|n| {
                let (first, last) = (&rest[0], &rest[n - 1]);
                same_text(
                    &old[first.old.start..last.old.end],
                    &new[first.new.start..last.new.end],
                )
            })
            .unwrap_or(1);
        let (moved, after) = rest.split_at(together);
        rest = after;
        let touched = moved.iter().any(|hunk| {
            // Lines that are put between two others are on both.
            let (first, last) = match hunk.lines.is_empty() {
                true => (hunk.lines.start, hunk.lines.start + 1),
                false => (hunk.lines.start + 1, hunk.lines.end),
            };
            lines
                .iter()
                .any(|(from, to)| *from as usize <= last && first <= *to as usize)
        });
        if touched {
            edits.extend(moved.iter().map(|hunk| edit(hunk, new)));
        }
    }
    // Lines that look alike, such as those of a lone `}`, can be taken for
    // one another.
    if weavejig_syntax::parse(&apply(old, &edits)).is_ok() {
        edits
    } else {
        between(old, new)
    }
}

/// Whether the two have the same characters, in any order and leaving out
/// whitespace.
fn same_text(a: &str, b: &str) -> bool {
    let sorted = |text: &str| {
        let mut chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
        chars.sort_unstable();
        chars
    };
    sorted(a) == sorted(b)
}

/// Applies edits that are in order and apart from each other.
pub fn apply(text: &str, edits: &[Edit]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for edit in edits {
        out.push_str(&text[last..usize::from(edit.range.start())]);
        out.push_str(&edit.replacement);
        last = usize::from(edit.range.end());
    }
    out + &text[last..]
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "import a.b;\nimport a.a;\nclass A {\nint x;\n\n\n\nint y;}\n";
    const NEW: &str = "import a.a;\nimport a.b;\n\nclass A {\n  int x;\n\n  int y;\n}\n";

    #[test]
    fn edits_make_the_new_text() {
        assert_eq!(apply(OLD, &between(OLD, NEW)), NEW);
        assert_eq!(apply(NEW, &between(NEW, OLD)), OLD);
        assert_eq!(between(OLD, OLD), []);
        assert_eq!(apply("", &between("", NEW)), NEW);
    }

    #[test]
    fn only_the_lines_asked_for_change() {
        let on = |lines: &[(u32, u32)]| apply(OLD, &layout_edits(OLD, NEW, lines));
        assert_eq!(on(&[]), OLD);
        assert_eq!(on(&[(1, 99)]), NEW);
        assert_eq!(on(&[(4, 4)]), OLD.replace("\nint x", "\n  int x"));
        // An import that moves is taken out where it was.
        let imports = on(&[(1, 1)]);
        assert!(
            imports.starts_with("import a.a;\nimport a.b;\n"),
            "{imports}"
        );
        assert!(imports.ends_with("\nint x;\n\n\n\nint y;}\n"), "{imports}");
    }
}
