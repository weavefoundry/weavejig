//! Prints how long each rule takes by itself over the Java files of a
//! directory, slowest first.
//!
//! `cargo run --release -p weavejig-linter --example rule_times -- DIR [N]`

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use weavejig_linter::{RuleSet, Source, all_rules, lint_tree};

fn java_files(dir: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            java_files(&path, found)?;
        } else if path.extension().is_some_and(|ext| ext == "java") {
            found.push(path);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("expected a directory")?;
    let count = args.next().map_or(Ok(40), |count| count.parse())?;
    let mut files = Vec::new();
    java_files(Path::new(&dir), &mut files)?;
    let mut sources = Vec::new();
    for file in files {
        if let Ok(text) = std::fs::read_to_string(&file) {
            sources.push((file, text));
        }
    }
    let start = Instant::now();
    let trees: Vec<_> = sources
        .iter()
        .map(|(_, text)| weavejig_syntax::parse(text).syntax())
        .collect();
    println!("{:>9.1?}  parsing {} files", start.elapsed(), trees.len());
    let time = |rules: &RuleSet| -> Duration {
        let start = Instant::now();
        for ((path, text), tree) in sources.iter().zip(&trees) {
            lint_tree(tree, Source::new(text, Some(path)), rules);
        }
        start.elapsed()
    };
    println!("{:>9.1?}  all rules", time(&RuleSet::all()));
    let mut times = Vec::new();
    for rule in all_rules() {
        let id = rule.meta().id;
        let alone = RuleSet::from_selection(Some(&[id.to_string()]), &[])?;
        times.push((time(&alone), id));
    }
    times.sort_unstable();
    println!("{:>9.1?}  the median rule", times[times.len() / 2].0);
    for (time, id) in times.iter().rev().take(count) {
        println!("{time:>9.1?}  {id}");
    }
    Ok(())
}
