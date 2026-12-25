//! Applying fixes to source text.

use std::collections::{BTreeMap, BTreeSet};

use weavejig_syntax::TextSize;

use crate::{Diagnostic, Edit, RuleSet, Source, lint};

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
/// Rules can ask for opposite things: one for `{}` and one for `{ }`. When
/// their fixes bring back a text there was before, the rule that comes first
/// by name has its way, and the others only report.
pub fn fix_all<'a>(source: impl Into<Source<'a>>, rules: &RuleSet) -> FixOutcome {
    let source = source.into();
    let path = source.path;
    let mut text = source.text.to_string();
    let mut fixed = 0;
    // Every text so far, with the rules that then changed it.
    let mut history: Vec<(String, BTreeSet<&'static str>)> = Vec::new();
    let mut overruled: BTreeSet<&'static str> = BTreeSet::new();
    let mut breaking = Vec::new();
    for pass in 0.. {
        let mut diagnostics = lint(Source::new(&text, path), rules);
        for diagnostic in &mut diagnostics {
            if pass >= MAX_PASSES || overruled.contains(diagnostic.rule) {
                diagnostic.fix = None;
            }
        }
        let (next, applied) = apply_fixes(&text, &diagnostics);
        if applied == 0 {
            return FixOutcome {
                text,
                fixed,
                remaining: diagnostics,
                breaking,
            };
        }
        let fixing: BTreeSet<&'static str> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.fix.is_some())
            .map(|diagnostic| diagnostic.rule)
            .collect();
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
            let mut found: Vec<&'static str> = fixing.iter().copied().filter(breaks).collect();
            if found.is_empty() {
                // They only do it together.
                found.extend(fixing);
            }
            overruled.extend(&found);
            breaking.extend(found);
            continue;
        }
        history.push((std::mem::replace(&mut text, next), fixing));
        fixed += applied;
        if let Some(from) = history.iter().position(|(earlier, _)| *earlier == text) {
            let undoing: BTreeSet<&'static str> =
                history.drain(from..).flat_map(|(_, rules)| rules).collect();
            overruled.extend(undoing.into_iter().next_back());
        }
    }
    unreachable!("the last pass applies no fixes")
}
