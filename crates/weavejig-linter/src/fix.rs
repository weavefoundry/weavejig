//! Applying fixes to source text.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use weavejig_syntax::{SyntaxNode, SyntaxToken, TextSize};

use crate::{Diagnostic, Edit, Fix, RuleSet, Source, lint};

/// Fixes can enable or conflict with other fixes, so they are applied in
/// passes. Real code settles in two or three; the cap is there for the
/// unforeseen.
const MAX_PASSES: usize = 50;

/// Applies the fixes of `diagnostics` to `text`.
///
/// Fixes are taken in source order. A fix whose edits overlap or touch a fix
/// already taken is skipped, so the result is always well-formed; the skipped
/// ones can be picked up by linting again. Returns the new text and the
/// number of fixes applied.
pub fn apply_fixes(text: &str, diagnostics: &[Diagnostic]) -> (String, usize) {
    let mut fixes: Vec<_> = diagnostics.iter().filter_map(|d| d.fix.as_ref()).collect();
    fixes.retain(|fix| !fix.edits.is_empty());
    fixes.sort_by_key(|fix| fix.edits.iter().map(|e| e.range.start()).min());

    // The edits taken, by where they start. No two of them touch.
    let mut taken: BTreeMap<TextSize, &Edit> = BTreeMap::new();
    let mut applied = 0;
    for fix in fixes {
        let mut edits: Vec<&Edit> = fix.edits.iter().collect();
        edits.sort_by_key(|edit| edit.range.start());
        // Those of one fix may touch, as long as their order is clear.
        let overlap = edits.windows(2).any(|pair| {
            pair[0].range.end() > pair[1].range.start()
                || pair[0].range.start() == pair[1].range.start()
        });
        // Those of two may not. Of the edits that start before this one
        // ends, the last is also the last to end.
        let conflicts = edits.iter().any(|edit| {
            taken
                .range(..=edit.range.end())
                .next_back()
                .is_some_and(|(_, other)| edit.range.start() <= other.range.end())
        });
        if !overlap && !conflicts {
            taken.extend(edits.into_iter().map(|edit| (edit.range.start(), edit)));
            applied += 1;
        }
    }

    let mut out = String::with_capacity(text.len());
    let mut last = TextSize::new(0);
    for edit in taken.values() {
        out.push_str(&text[usize::from(last)..usize::from(edit.range.start())]);
        out.push_str(&edit.replacement);
        last = edit.range.end();
    }
    out.push_str(&text[usize::from(last)..]);
    (out, applied)
}

/// Whether a fix would throw away a comment, such as one between a cast and
/// what is cast. What someone wrote for people to read is not a fix's to
/// delete, whatever else would be better without it.
pub(crate) fn drops_comment(root: &SyntaxNode, text: &str, fix: &Fix) -> bool {
    let deleted: Vec<SyntaxToken> = fix
        .edits
        .iter()
        .filter(|edit| {
            let old = &text[edit.range];
            old.contains("//") || old.contains("/*")
        })
        .flat_map(|edit| {
            let first = root.token_at_offset(edit.range.start()).right_biased();
            std::iter::successors(first, SyntaxToken::next_token)
                .take_while(|token| token.text_range().start() < edit.range.end())
                .filter(|token| {
                    token.kind().is_comment() && edit.range.contains_range(token.text_range())
                })
        })
        .collect();
    if deleted.is_empty() {
        return false;
    }
    // A fix may move a comment, or lay it out anew.
    let words = |text: &str| -> String { text.chars().filter(|c| c.is_alphanumeric()).collect() };
    // What of the replacements may be in comments.
    let comments = fix.edits.iter().filter_map(|edit| {
        let text = &edit.replacement;
        let start = text.find("//").into_iter().chain(text.find("/*")).min()?;
        Some(&text[start..])
    });
    let mut kept = words(&comments.collect::<String>());
    deleted.iter().any(|comment| {
        let comment_words = words(comment.text());
        // The words of Javadoc change along with its tags.
        if comment.text().starts_with("/**") {
            return kept.is_empty() && !comment_words.is_empty();
        }
        // The same comment may be there twice.
        let Some(at) = kept.find(&comment_words) else {
            return true;
        };
        kept.replace_range(at..at + comment_words.len(), "");
        false
    })
}

#[derive(Debug, Clone)]
pub struct FixOutcome {
    /// The source text after fixing.
    pub text: String,
    /// How many fixes were applied, over all passes.
    pub fixed: usize,
    /// Diagnostics that remain in the fixed text. None of them has a fix that
    /// could still be applied.
    pub remaining: Vec<Diagnostic>,
    /// The rules whose fixes were left out because the code would no longer
    /// parse with them. There should not be any.
    pub breaking: Vec<&'static str>,
}

/// Lints `text` and applies fixes until none are left to apply.
///
/// Rules can ask for opposite things: one for `{}` and one for `{ }`. Their
/// fixes then lead from one text to the next and back again. Of the texts
/// they go through, the result is the one that the fewest rules object to,
/// with the say going to the rule that comes first by name, and then the one
/// with the fewest problems. So it does not depend on where the fixes
/// started. What is wrong with it is only reported.
pub fn fix_all<'a>(source: impl Into<Source<'a>>, rules: &RuleSet) -> FixOutcome {
    let source = source.into();
    let path = source.path;
    let mut text = source.text.to_string();
    let mut fixed = 0;
    let mut history: Vec<Pass> = Vec::new();
    let mut overruled: BTreeSet<&'static str> = BTreeSet::new();
    let mut breaking = Vec::new();
    loop {
        let mut diagnostics = lint(Source::new(&text, path), rules);
        for diagnostic in &mut diagnostics {
            if overruled.contains(diagnostic.rule) {
                diagnostic.fix = None;
            }
        }
        let (next, applied) = apply_fixes(&text, &diagnostics);
        let repeated = history.iter().position(|earlier| earlier.text == text);
        if applied == 0 || repeated.is_some() || history.len() >= MAX_PASSES {
            // Of the texts that fixes lead from and to in a circle, the
            // same one is taken wherever in the circle they started.
            let settled = repeated.and_then(|from| {
                let circle = history.drain(from..);
                circle.min_by_key(|pass| {
                    let left = &pass.diagnostics;
                    let rules: BTreeSet<&str> = left.iter().map(|left| left.rule).collect();
                    (rules.len(), Reverse(rules), left.len(), pass.text.clone())
                })
            });
            if let Some(settled) = settled {
                text = settled.text;
                fixed = settled.fixed;
                diagnostics = settled.diagnostics;
            }
            for diagnostic in &mut diagnostics {
                diagnostic.fix = None;
            }
            return FixOutcome {
                text,
                fixed,
                remaining: diagnostics,
                breaking,
            };
        }
        // A fix must never break the code. If one does, its rule is left out.
        if !weavejig_syntax::parse(&next).is_ok() {
            debug_assert!(false, "a lint fix produced code that does not parse");
            let breaks = |rule: &&'static str| {
                let alone: Vec<Diagnostic> = diagnostics
                    .iter()
                    .filter(|diagnostic| diagnostic.rule == *rule)
                    .cloned()
                    .collect();
                !weavejig_syntax::parse(&apply_fixes(&text, &alone).0).is_ok()
            };
            let fixing: BTreeSet<&'static str> = diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.fix.is_some())
                .map(|diagnostic| diagnostic.rule)
                .collect();
            let mut found: Vec<&'static str> = fixing.iter().copied().filter(breaks).collect();
            if found.is_empty() {
                // They only do it together.
                found.extend(fixing);
            }
            overruled.extend(&found);
            breaking.extend(found);
            continue;
        }
        history.push(Pass {
            text: std::mem::replace(&mut text, next),
            fixed,
            diagnostics,
        });
        fixed += applied;
    }
}

/// What [`fix_all`] found before one of its passes.
struct Pass {
    text: String,
    /// How many fixes led to the text.
    fixed: usize,
    diagnostics: Vec<Diagnostic>,
}
