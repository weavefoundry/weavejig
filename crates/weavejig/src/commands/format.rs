//! `weavejig format`.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::builder::ArgPredicate;
use clap::{Args, ValueEnum};
use rayon::prelude::*;
use weavejig::config::{Loaded, StyleName};
use weavejig::edits;
use weavejig::files::{self, Exclude};
use weavejig::output::{self, FileError, FormatReport, JsonDiagnostic, count};
use weavejig_formatter::{FormatError, FormatOptions, format};

use super::{EXIT_ERROR, EXIT_FINDINGS, EXIT_OK, STDIN};

#[derive(Args)]
pub struct FormatArgs {
    /// Files or directories to format; `-` formats standard input to standard output
    #[arg(
        default_value = ".",
        default_value_if("stdin_filename", ArgPredicate::IsPresent, "-")
    )]
    paths: Vec<PathBuf>,

    /// Change nothing; exit with status 1 if any file would be reformatted
    #[arg(long)]
    check: bool,

    /// Change nothing; print what would change, and exit with status 1 if that is anything
    #[arg(long, conflicts_with_all = ["check", "output_format"])]
    diff: bool,

    /// Change only these lines of the file, counted from 1; may be given several times
    #[arg(long, value_name = "FIRST:LAST", value_parser = parse_lines)]
    lines: Vec<(u32, u32)>,

    /// Formatting style, overriding the configuration
    #[arg(long, value_enum)]
    style: Option<StyleName>,

    #[arg(long, value_enum, default_value = "text", value_name = "FORMAT")]
    output_format: OutputFormat,

    /// The file that standard input is the text of
    #[arg(long, value_name = "FILE")]
    pub stdin_filename: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    /// The files that change, and how many
    Text,
    /// Everything, for tools
    Json,
}

fn parse_lines(text: &str) -> Result<(u32, u32), String> {
    let (first, last) = text.split_once(':').unwrap_or((text, text));
    match (first.parse::<u32>(), last.parse::<u32>()) {
        (Ok(first), Ok(last)) if 0 < first && first <= last => Ok((first, last)),
        _ => Err("expected a line or `FIRST:LAST`".to_string()),
    }
}

/// What became of a file.
enum Formatted {
    Unchanged,
    /// With the difference, if that is what was asked for.
    Changed(String),
    /// The syntax errors that keep it from being formatted.
    Invalid(Vec<JsonDiagnostic>),
}

struct Formatter<'a> {
    options: FormatOptions,
    lines: &'a [(u32, u32)],
}

impl Formatter<'_> {
    /// The formatted text, or the syntax errors in the text.
    fn format(&self, file: &str, text: &str) -> Result<Result<String, Vec<JsonDiagnostic>>> {
        match format(text, &self.options) {
            Ok(formatted) if self.lines.is_empty() => Ok(Ok(formatted)),
            Ok(formatted) => Ok(Ok(edits::apply(
                text,
                &edits::layout_edits(text, &formatted, self.lines),
            ))),
            Err(FormatError::Syntax(errors)) => Ok(Err(output::syntax_errors(file, text, &errors))),
            Err(error) => bail!("{file}: {error}"),
        }
    }
}

pub fn run(args: FormatArgs, loaded: &Loaded) -> Result<u8> {
    let formatter = Formatter {
        options: loaded.config.format_options(args.style),
        lines: &args.lines,
    };
    let exclude = Exclude::new(&loaded.root, &loaded.config.exclude)?;
    if super::is_stdin(&args.paths, args.stdin_filename.as_deref())? {
        return format_stdin(&args, &formatter, &exclude);
    }
    let one_file = matches!(&args.paths[..], [path] if path.is_file());
    if !args.lines.is_empty() && !one_file {
        bail!("`--lines` needs one file, or standard input");
    }

    let files = files::discover(&args.paths, &exclude)?;
    // A file that cannot be read or written fails on its own; the others
    // are still formatted and reported.
    let results: Vec<Result<Formatted>> = files
        .par_iter()
        .map(|path| {
            let file = files::name(path);
            super::guarded(&file, || format_file(path, &file, &args, &formatter))
        })
        .collect();

    let mut report = FormatReport::default();
    let mut diffs = String::new();
    for (path, result) in files.iter().zip(results) {
        let file = files::name(path);
        match result {
            Ok(Formatted::Unchanged) => report.summary.unchanged += 1,
            Ok(Formatted::Changed(diff)) => {
                diffs.push_str(&diff);
                report.changed.push(file);
            }
            Ok(Formatted::Invalid(diagnostics)) => {
                eprint!("{}", output::render_lines(&diagnostics));
                report.summary.failed += 1;
                report.diagnostics.extend(diagnostics);
            }
            Err(error) => {
                eprintln!("error: {error:#}");
                report.summary.failed += 1;
                report.errors.push(FileError {
                    file,
                    message: format!("{error:#}"),
                });
            }
        }
    }
    report.summary.changed = report.changed.len();
    if args.diff {
        super::print(&diffs)?;
        eprint!("{}", summary(&report, true));
    } else if args.output_format == OutputFormat::Json {
        super::print(&(serde_json::to_string_pretty(&report)? + "\n"))?;
    } else {
        let mut out = String::new();
        if args.check {
            for file in &report.changed {
                out.push_str(&format!("Would reformat: {file}\n"));
            }
        }
        super::print(&(out + &summary(&report, args.check)))?;
    }
    Ok(if report.summary.failed > 0 {
        EXIT_ERROR
    } else if (args.check || args.diff) && report.summary.changed > 0 {
        EXIT_FINDINGS
    } else {
        EXIT_OK
    })
}

fn format_file(
    path: &Path,
    file: &str,
    args: &FormatArgs,
    formatter: &Formatter<'_>,
) -> Result<Formatted> {
    let text = super::read(path)?;
    let formatted = match formatter.format(file, &text)? {
        Ok(formatted) => formatted,
        Err(diagnostics) => return Ok(Formatted::Invalid(diagnostics)),
    };
    if formatted == text {
        return Ok(Formatted::Unchanged);
    }
    let mut diff = String::new();
    if args.diff {
        diff = super::diff(file, &text, &formatted);
    } else if !args.check {
        super::write(path, &formatted)?;
    }
    Ok(Formatted::Changed(diff))
}

fn summary(report: &FormatReport, dry_run: bool) -> String {
    let summary = &report.summary;
    let verb = if dry_run {
        "would be reformatted"
    } else {
        "reformatted"
    };
    let mut out = format!(
        "{} {verb}, {} unchanged",
        count(summary.changed, "file"),
        summary.unchanged
    );
    if summary.failed > 0 {
        out.push_str(&format!(", {} could not be formatted", summary.failed));
    }
    out + ".\n"
}

fn format_stdin(args: &FormatArgs, formatter: &Formatter<'_>, exclude: &Exclude) -> Result<u8> {
    let text = super::read_stdin()?;
    let path = args.stdin_filename.as_deref();
    let file = path.map_or(STDIN.to_string(), files::name);
    let formatted = if path.is_some_and(|path| exclude.matches(path)) {
        text.clone()
    } else {
        match super::guarded(&file, || formatter.format(&file, &text))? {
            Ok(formatted) => formatted,
            Err(diagnostics) => {
                eprint!("{}", output::render_lines(&diagnostics));
                return Ok(EXIT_ERROR);
            }
        }
    };
    let changed = formatted != text;
    if args.diff {
        super::print(&super::diff(&file, &text, &formatted))?;
    } else if !args.check {
        super::print(&formatted)?;
    }
    Ok(if (args.check || args.diff) && changed {
        EXIT_FINDINGS
    } else {
        EXIT_OK
    })
}
