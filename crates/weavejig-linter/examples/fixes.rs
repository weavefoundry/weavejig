//! Prints what each pass of fixing a file does, to find out why fixes do
//! not come to an end or break the code.
//!
//! `cargo run -p weavejig-linter --example fixes -- File.java [rule...]`

use std::path::Path;

use weavejig_linter::{RuleSet, Source, apply_fixes, lint};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let file = args.next().ok_or("expected a file")?;
    let rules: Vec<String> = args.collect();
    let rules = if rules.is_empty() {
        RuleSet::all()
    } else {
        RuleSet::from_selection(Some(&rules), &[])?
    };
    let mut text = std::fs::read_to_string(&file)?;
    for pass in 1..=12 {
        let diagnostics = lint(Source::new(&text, Some(Path::new(&file))), &rules);
        let (next, applied) = apply_fixes(&text, &diagnostics);
        if applied == 0 && diagnostics.iter().all(|d| d.fix.is_none()) {
            break;
        }
        println!("=== pass {pass}: {applied} fixes");
        for diagnostic in &diagnostics {
            let Some(fix) = &diagnostic.fix else {
                continue;
            };
            for edit in &fix.edits {
                let line = text[..usize::from(edit.range.start())]
                    .matches('\n')
                    .count()
                    + 1;
                println!(
                    "{line}: {}: {:?} -> {:?}",
                    diagnostic.rule, &text[edit.range], edit.replacement
                );
            }
        }
        if !weavejig_syntax::parse(&next).is_ok() {
            println!("=== broken:\n{next}");
            break;
        }
        text = next;
    }
    Ok(())
}
