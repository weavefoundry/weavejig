//! `weavejig check`.

use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::builder::ArgPredicate;
use clap::{Args, ValueEnum};
use rayon::prelude::*;
use weavejig::config::{Loaded, PerFileIgnores, SelectionOverrides};
use weavejig::files::{self, Exclude};
use weavejig::output::{self, FileError, JsonDiagnostic, Report, count};
use weavejig_linter::{RuleSet, Source, fix_all, lint};

use super::{EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, STDIN};

#[derive(Args)]
pub struct CheckArgs {
    /// Files or directories to lint; `-` reads standard input
    #[arg(
        default_value = ".",
        default_value_if("stdin_filename", ArgPredicate::IsPresent, "-")
    )]
    paths: Vec<PathBuf>,

    /// Apply fixes, and report only what could not be fixed
    #[arg(long)]
    fix: bool,

    /// Change nothing; print what `--fix` would change, and exit with status 1 if that is anything
    #[arg(long, conflicts_with_all = ["fix", "output_format"])]
    diff: bool,

    #[arg(long, value_enum, default_value = "text", value_name = "FORMAT")]
    output_format: OutputFormat,

    /// Run only these rules (comma-separated), overriding the configuration.
    /// `all` stands for every rule, `checkstyle` and `pmd` for those that
    /// mirror one, `pmd:errorprone` for those of a category
    #[arg(long, value_delimiter = ',', value_name = "RULES")]
    select: Vec<String>,

    /// Run these rules as well as the selected ones (comma-separated)
    #[arg(long, value_delimiter = ',', value_name = "RULES")]
    extend_select: Vec<String>,

    /// Skip these rules (comma-separated), overriding the configuration
    #[arg(long, value_delimiter = ',', value_name = "RULES")]
    ignore: Vec<String>,

    /// The file that standard input is the text of
    #[arg(long, value_name = "FILE")]
    pub stdin_filename: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    /// One line per problem
    Text,
    /// How many problems each rule found
    Summary,
    /// Everything, for tools
    Json,
    /// Annotations on a GitHub Actions run
    Github,
    /// For code scanning services
    Sarif,
    /// What Checkstyle writes, for tools that read that
    Checkstyle,
}

struct Checked {
    diagnostics: Vec<JsonDiagnostic>,
    fixed: usize,
    /// What the fixes made of the text, if they were asked for and changed it.
    changed: Option<String>,
}

struct Checker<'a> {
    rules: RuleSet,
    per_file_ignores: PerFileIgnores,
    fix: bool,
    loaded: &'a Loaded,
}

impl Checker<'_> {
    /// `path` is `None` for text that is in no file.
    fn check(&self, file: &str, path: Option<&Path>, text: &str) -> Checked {
        let ignored = path.map_or_else(Vec::new, |path| self.per_file_ignores.for_path(path));
        let narrowed;
        let rules = if ignored.is_empty() {
            &self.rules
        } else {
            narrowed = self.rules.without(&ignored);
            &narrowed
        };
        let source = Source::new(text, path);
        if self.fix {
            let outcome = fix_all(source, rules);
            Checked {
                diagnostics: output::convert(file, &outcome.text, &outcome.remaining),
                fixed: outcome.fixed,
                changed: (outcome.text != text).then_some(outcome.text),
            }
        } else {
            Checked {
                diagnostics: output::convert(file, text, &lint(source, rules)),
                fixed: 0,
                changed: None,
            }
        }
    }

    fn report(&self, results: Vec<Checked>, errors: Vec<FileError>) -> Report {
        let fixed = results.iter().map(|checked| checked.fixed).sum();
        let files = results
            .into_iter()
            .map(|checked| checked.diagnostics)
            .collect();
        Report::new(files, errors, fixed, self.loaded.config.fail_on())
    }
}

pub fn run(args: CheckArgs, loaded: &Loaded) -> Result<u8> {
    let rules = loaded.config.rules(&SelectionOverrides {
        select: &args.select,
        extend_select: &args.extend_select,
        ignore: &args.ignore,
    })?;
    let checker = Checker {
        // Files that rules are told to read are named from where the
        // configuration is.
        rules: rules.with_base_dir(&loaded.root),
        per_file_ignores: loaded.config.per_file_ignores(&loaded.root)?,
        fix: args.fix || args.diff,
        loaded,
    };
    let exclude = Exclude::new(&loaded.root, &loaded.config.exclude)?;
    if super::is_stdin(&args.paths, args.stdin_filename.as_deref())? {
        return check_stdin(&args, &checker, &exclude);
    }

    let files = files::discover(&args.paths, &exclude)?;
    let outcomes: Vec<Result<(Checked, String)>> = files
        .par_iter()
        .map(|path| {
            let file = files::name(path);
            super::guarded(&file, || {
                let text = super::read(path)?;
                let checked = checker.check(&file, Some(path), &text);
                let mut diff = String::new();
                if let Some(changed) = &checked.changed {
                    if args.diff {
                        diff = super::diff(&file, &text, changed);
                    } else {
                        super::write(path, changed)?;
                    }
                }
                Ok((checked, diff))
            })
        })
        .collect();
    // A file that could not be read or written is reported and the rest are
    // still checked, so one bad file does not hide the others.
    let (mut results, mut errors) = (Vec::with_capacity(outcomes.len()), Vec::new());
    let mut diffs = String::new();
    for (outcome, path) in outcomes.into_iter().zip(&files) {
        match outcome {
            Ok((checked, diff)) => {
                results.push(checked);
                diffs.push_str(&diff);
            }
            Err(error) => {
                eprintln!("error: {error:#}");
                errors.push(FileError {
                    file: files::name(path),
                    message: format!("{error:#}"),
                });
            }
        }
    }
    let failed = errors.len();
    let report = checker.report(results, errors);
    let found = if args.diff {
        super::print(&diffs)?;
        !diffs.is_empty()
    } else {
        super::print(&render(&report, args.output_format)?)?;
        report.summary.failing > 0
    };
    Ok(if failed > 0 {
        eprintln!("{} could not be checked.", count(failed, "file"));
        EXIT_ERROR
    } else if found {
        EXIT_FINDINGS
    } else {
        EXIT_OK
    })
}

fn check_stdin(args: &CheckArgs, checker: &Checker<'_>, exclude: &Exclude) -> Result<u8> {
    let text = super::read_stdin()?;
    let path = args.stdin_filename.as_deref();
    let file = path.map_or(STDIN.to_string(), files::name);
    let mut results = Vec::new();
    let mut changed = None;
    if !path.is_some_and(|path| exclude.matches(path)) {
        let mut checked = super::guarded(&file, || Ok(checker.check(&file, path, &text)))?;
        changed = checked.changed.take();
        results.push(checked);
    }
    if args.diff {
        let Some(changed) = changed else {
            return Ok(EXIT_OK);
        };
        super::print(&super::diff(&file, &text, &changed))?;
        return Ok(EXIT_FINDINGS);
    }
    let report = checker.report(results, Vec::new());
    let rendered = render(&report, args.output_format)?;
    if args.fix {
        // With `--fix`, standard output carries the fixed source, so the
        // report goes to standard error.
        super::print(changed.as_deref().unwrap_or(&text))?;
        eprint!("{rendered}");
    } else {
        super::print(&rendered)?;
    }
    Ok(if report.summary.failing > 0 {
        EXIT_FINDINGS
    } else {
        EXIT_OK
    })
}

fn render(report: &Report, format: OutputFormat) -> Result<String> {
    Ok(match format {
        OutputFormat::Text => output::render_text(report),
        OutputFormat::Summary => output::render_summary(report),
        OutputFormat::Json => serde_json::to_string_pretty(report)? + "\n",
        OutputFormat::Github => output::render_github(report),
        OutputFormat::Sarif => serde_json::to_string_pretty(&output::sarif(report))? + "\n",
        OutputFormat::Checkstyle => output::render_checkstyle(report),
    })
}
