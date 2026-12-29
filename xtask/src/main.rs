//! Development tasks for WeaveJig. Run with `cargo xtask <command>`.

mod fetch;
mod fixes;

mod format_diff;
mod gjf;
mod java;
mod lint_score;
mod manifest;
mod mutate;
mod notices;
mod robustness;
mod score;
mod scramble;
mod variants;

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};

use weavejig::reference::{MARKER, rules_markdown};

use weavejig_linter::RuleSet;

use crate::manifest::{Manifest, repo_root};

/// See `STACK_SIZE` in the `weavejig` binary.
const STACK_SIZE: usize = 32 * 1024 * 1024;

#[derive(Parser)]
#[command(name = "xtask", about = "Development tasks for WeaveJig")]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Score the parser, formatter and linter against their reference tools
    Score {
        /// Corpus to score: `smoke` (in the repository), `dev` or `held-out`
        #[arg(long, default_value = "smoke")]
        set: String,

        /// Score these directories instead of a named set
        #[arg(long, value_name = "DIR")]
        corpus: Vec<PathBuf>,

        /// Print the scores as JSON
        #[arg(long)]
        json: bool,

        /// How many disagreements to list for each part
        #[arg(long, default_value_t = 10, value_name = "N")]
        show: usize,

        /// Score only these parts (comma-separated); all of them by default
        #[arg(long, value_enum, value_delimiter = ',', value_name = "PARTS")]
        part: Vec<Part>,

        /// Score only these rules of the linter (comma-separated), and list
        /// their disagreements
        #[arg(long, value_delimiter = ',', value_name = "RULES")]
        rule: Vec<String>,

        /// Take over the configuration of this codebase only
        #[arg(long, value_name = "CODEBASE")]
        config: Option<String>,

        /// Write what the formatter does differently from the reference to
        /// this directory, as diffs from the reference's output to WeaveJig's
        #[arg(long, value_name = "DIR")]
        diffs: Option<PathBuf>,

        /// Run the reference tools again instead of reusing their earlier
        /// output for the same files
        #[arg(long)]
        no_cache: bool,
    },
    /// Check that nothing panics, that formatting is stable, and that lint
    /// fixes settle, on a corpus and on changed copies of its files
    Robustness {
        /// Corpus to use: `smoke` (in the repository) or `dev`
        #[arg(long, default_value = "smoke")]
        set: String,

        /// Use these directories instead of a named set
        #[arg(long, value_name = "DIR")]
        corpus: Vec<PathBuf>,

        /// Use one file in this many
        #[arg(long, default_value_t = 1, value_name = "N")]
        every: usize,

        /// How many files to list for each kind of failure
        #[arg(long, default_value_t = 10, value_name = "N")]
        show: usize,
    },
    /// Check that code compiles as before once every lint fix is applied
    Fixes {
        /// Corpus to use: `dev`
        #[arg(long, default_value = "dev")]
        set: String,

        /// Use these directories instead of a named set
        #[arg(long, value_name = "DIR")]
        corpus: Vec<PathBuf>,

        /// Apply the fixes of this rule only
        #[arg(long, value_name = "RULE")]
        rule: Option<String>,

        /// Libraries to compile the code with, as `javac -cp` takes them
        #[arg(long, value_name = "PATH")]
        class_path: Option<String>,

        /// How many new errors to list
        #[arg(long, default_value_t = 40, value_name = "N")]
        show: usize,
    },
    /// Print a file with its whitespace scrambled as the formatter score does,
    /// to reproduce a disagreement on scrambled input
    Scramble {
        /// A Java file
        file: PathBuf,
    },
    /// Bring the list of rules in `docs/rules.md` up to date
    Docs,
    /// Write the license notices of the libraries in the binary, which are
    /// passed on with it
    Notices {
        /// The target the binary is for; by default this machine
        #[arg(long, value_name = "TARGET")]
        target: Option<String>,

        /// Directory to write them to
        out: PathBuf,
    },
    /// Download what scoring needs into `.weavejig/`
    Fetch {
        what: FetchTarget,

        /// Which corpus set to download
        #[arg(long, default_value = "dev")]
        set: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Part {
    Parser,
    Formatter,
    Linter,
    /// Only the linter's takeover of the codebases' own configurations
    Takeover,
}

#[derive(Clone, Copy, ValueEnum)]
enum FetchTarget {
    /// google-java-format, Checkstyle and PMD
    References,
    /// The open-source codebases of a corpus set
    Corpus,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let worker = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || run(cli))?;
    match worker.join() {
        Ok(result) => result,
        Err(_) => bail!("xtask crashed"),
    }
}

fn run(cli: Cli) -> Result<()> {
    rayon::ThreadPoolBuilder::new()
        .stack_size(STACK_SIZE)
        .build_global()
        .ok();
    let manifest = Manifest::load()?;
    match cli.command {
        Task::Fetch {
            what: FetchTarget::References,
            ..
        } => fetch::references(&manifest),
        Task::Fetch {
            what: FetchTarget::Corpus,
            set,
        } => fetch::corpus(&manifest, &set),
        Task::Score {
            set,
            corpus,
            json,
            show,
            part,
            rule,
            config,
            diffs,
            no_cache,
        } => {
            let options = ScoreOptions {
                json,
                show,
                parts: part,
                rules: rule,
                config,
                diffs,
                use_cache: !no_cache,
            };
            score(&manifest, &set, corpus, &options)
        }
        Task::Robustness {
            set,
            corpus,
            every,
            show,
        } => {
            if set == "held-out" {
                bail!("the held-out set is for measuring only");
            }
            let (_, dirs) = corpus_dirs(&manifest, &set, corpus)?;
            let (mut sources, _) = score::load_sources(&dirs)?;
            let mut place = 0;
            sources.retain(|_| {
                place += 1;
                (place - 1) % every.max(1) == 0
            });
            if !robustness::check(&sources, show) {
                bail!("not all checks held");
            }
            Ok(())
        }
        Task::Fixes {
            set,
            corpus,
            rule,
            class_path,
            show,
        } => {
            if set == "held-out" {
                bail!("the held-out set is for measuring only");
            }
            let rules = match &rule {
                Some(rule) => RuleSet::from_selection(Some(std::slice::from_ref(rule)), &[])?,
                None => RuleSet::all(),
            };
            let jdk = java::locate(newest_jdk(&manifest)).map_err(anyhow::Error::msg)?;
            let (_, dirs) = corpus_dirs(&manifest, &set, corpus)?;
            let (sources, _) = score::load_sources(&dirs)?;
            // `javac` runs in another directory.
            let class_path = match &class_path {
                Some(path) => {
                    let here = std::env::current_dir()?;
                    let paths = std::env::split_paths(path).map(|path| here.join(path));
                    Some(std::env::join_paths(paths)?.to_string_lossy().into_owned())
                }
                None => None,
            };
            if !fixes::check(&sources, &rules, &jdk, class_path.as_deref(), show)? {
                bail!("fixes broke some of the code");
            }
            Ok(())
        }
        Task::Docs => {
            let path = repo_root().join("docs/rules.md");
            let text = std::fs::read_to_string(&path)?;
            let Some((introduction, _)) = text.split_once(MARKER) else {
                bail!("{} lost its marker, {MARKER}", path.display());
            };
            std::fs::write(&path, introduction.to_string() + MARKER + &rules_markdown())?;
            Ok(())
        }
        Task::Notices { target, out } => notices::write(target, &out),
        Task::Scramble { file } => {
            let text = std::fs::read_to_string(&file)
                .with_context(|| format!("cannot read {}", file.display()))?;
            print!("{}", scramble::scramble(&text));
            Ok(())
        }
    }
}

/// The JDK to run `javac` of: the newest that one of the tools requires, so
/// that all parts are judged against the same Java version.
fn newest_jdk(manifest: &Manifest) -> u32 {
    let required = manifest.references.values().map(|tool| tool.min_jdk);
    required.max().unwrap_or(17)
}

struct ScoreOptions {
    json: bool,
    show: usize,
    /// Empty for every part.
    parts: Vec<Part>,
    rules: Vec<String>,
    config: Option<String>,
    diffs: Option<PathBuf>,
    use_cache: bool,
}

/// The name of a corpus, and the directories that hold it.
fn corpus_dirs(
    manifest: &Manifest,
    set: &str,
    corpus: Vec<PathBuf>,
) -> Result<(String, Vec<PathBuf>)> {
    Ok(if !corpus.is_empty() {
        ("custom".to_string(), corpus)
    } else if set == "smoke" {
        (
            set.to_string(),
            vec![repo_root().join("corpus").join("smoke")],
        )
    } else {
        let codebases = manifest.codebases(set);
        if codebases.is_empty() {
            bail!("unknown corpus set `{set}`; expected `smoke`, `dev` or `held-out`");
        }
        if let Some(missing) = codebases
            .iter()
            .find(|codebase| !fetch::is_fetched(codebase))
        {
            bail!(
                "`{}` is not downloaded; run `cargo xtask fetch corpus --set {set}`",
                missing.name
            );
        }
        (
            set.to_string(),
            codebases
                .iter()
                .map(|codebase| codebase.checkout_dir())
                .collect(),
        )
    })
}

fn score(
    manifest: &Manifest,
    set: &str,
    corpus: Vec<PathBuf>,
    options: &ScoreOptions,
) -> Result<()> {
    let (json, show) = (options.json, options.show);
    let wanted = |part: Part| options.parts.is_empty() || options.parts.contains(&part);
    let is_known = |rule: &String| {
        let mut known = weavejig_linter::all_rules().iter();
        known.any(|known| known.meta().id == rule)
    };
    if let Some(unknown) = options.rules.iter().find(|rule| !is_known(rule)) {
        bail!("unknown lint rule `{unknown}`");
    }
    let (label, dirs) = corpus_dirs(manifest, set, corpus)?;
    // The held-out set exists to measure, not to debug against.
    let blind = label == "held-out";
    if blind && options.diffs.is_some() {
        bail!("`--diffs` would show the files of the held-out set, which is for measuring only");
    }

    let (sources, skipped) = score::load_sources(&dirs)?;
    if sources.is_empty() {
        bail!("no Java files found in the {label} corpus");
    }
    let jdk = java::locate(newest_jdk(manifest));

    let mut scores = Vec::new();
    if wanted(Part::Parser) {
        for input in [score::ParserInput::AsIs, score::ParserInput::Mutated] {
            scores.push(score::parser(&sources, &jdk, input)?);
        }
    }
    if wanted(Part::Formatter) {
        let options = score::FormatterOptions {
            use_cache: options.use_cache,
            diffs: options.diffs.as_deref(),
        };
        for input in [score::FormatInput::AsIs, score::FormatInput::Scrambled] {
            scores.push(score::formatter(
                &sources, &dirs, manifest, input, &options,
            )?);
        }
    }
    let settings = lint_score::Settings {
        use_cache: options.use_cache,
        only_rules: &options.rules,
    };
    if wanted(Part::Linter) {
        scores.push(lint_score::checkstyle(&sources, manifest, &settings)?);
        scores.push(lint_score::pmd(&sources, manifest, &settings)?);
        scores.push(lint_score::options(&sources, manifest, &settings)?);
        // Coverage has no single rule's disagreements to list.
        if options.rules.is_empty() {
            for config in ["sun_checks", "google_checks"] {
                scores.push(lint_score::coverage(&sources, manifest, &settings, config)?);
            }
            scores.push(lint_score::pmd_coverage(&sources, manifest, &settings)?);
        }
    }
    // `--part takeover` asks for these alone; with the linter they come
    // anyway, unless some rules are being worked on: these run all of them.
    if (wanted(Part::Linter) && options.rules.is_empty()) || options.parts.contains(&Part::Takeover)
    {
        // The codebases that are checked with Checkstyle themselves: how
        // well their own configuration is taken over, on their own code
        // and on the rest of the set.
        let codebases = manifest.codebases(&label);
        let overs: &[lint_score::Over] = if codebases.len() > 1 {
            &[lint_score::Over::Own, lint_score::Over::Others]
        } else {
            &[lint_score::Over::Own]
        };
        for over in overs {
            let codebases = codebases.iter().filter(|codebase| {
                options
                    .config
                    .as_ref()
                    .is_none_or(|only| *only == codebase.name)
            });
            for codebase in codebases.clone() {
                if let Some(config) = &codebase.checkstyle_config {
                    scores.push(lint_score::takeover(
                        codebase, config, &sources, manifest, &settings, *over,
                    )?);
                }
            }
            // And those that are checked with PMD.
            for codebase in codebases {
                if let Some(ruleset) = &codebase.pmd_ruleset {
                    scores.push(lint_score::pmd_takeover(
                        codebase, ruleset, &sources, manifest, &settings, *over,
                    )?);
                }
            }
        }
    }

    if json {
        let report = serde_json::json!({
            "corpus": label,
            "files": sources.len(),
            "skipped": skipped,
            "scores": scores,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    print!("{}", score::render(&label, sources.len(), skipped, &scores));
    for score in &scores {
        print!("{}", score::render_formatter(score));
    }
    for score in &scores {
        print!("{}", lint_score::render_rules(score));
    }
    for score in &scores {
        if score.mismatches.is_empty() || show == 0 {
            continue;
        }
        // Which checks have no rule says nothing about the corpus's files.
        if blind && score.part != "Coverage" {
            println!(
                "\n{}: {} disagreements (not listed for held-out sets)",
                score.part,
                score.mismatches.len()
            );
            continue;
        }
        if score.part == "Coverage" {
            let what = if score.reference.starts_with("PMD") {
                "Rules"
            } else {
                "Checks"
            };
            println!("\n{what} of {} without a rule:", score.reference);
        } else {
            println!("\n{} disagreements with {}:", score.part, score.reference);
        }
        if score.reference.ends_with(", scrambled") {
            println!("  (reproduce the input with `cargo xtask scramble <file>`)");
        }
        for mismatch in score.mismatches.iter().take(show) {
            println!("  {mismatch}");
        }
        if score.mismatches.len() > show {
            println!(
                "  ... and {} more (raise --show to see them)",
                score.mismatches.len() - show
            );
        }
    }
    Ok(())
}
