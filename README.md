# WeaveJig

A fast, native linter and formatter for Java in a single binary. Written in Rust. No JVM required.

## Goal

Replace google-java-format, Checkstyle, and PMD with one tool and one config file.

## Outcomes

1. **Formatter:** output identical to google-java-format, verified against large open-source codebases.
2. **Linter:** the most-used syntax-level Checkstyle and PMD rules, with automatic fixes.
3. **One binary, one config:** starts in milliseconds and works with Maven, Gradle, or no build tool.
4. **Machine-readable output:** JSON diagnostics with exact locations and fixes, for editors, CI, and coding agents.

## Measuring progress

Each part is scored against an existing tool, over a corpus of open-source Java:

| Part | Reference | Score |
|---|---|---|
| Parser | `javac` | Share of files accepted or rejected the same way |
| Formatter | google-java-format | Share of files with identical output |
| Linter | Checkstyle, PMD | Share of diagnostics matching by rule and line |

The linter has a second score, coverage: of the diagnostics that Checkstyle's own `sun_checks` and `google_checks` configurations and PMD's `quickstart` ruleset report, the share that comes from checks WeaveJig has a rule for. Agreement says how good the rules are; coverage says how many there are.

And a third, takeover, for the codebases of the corpus that are checked with Checkstyle or PMD themselves: `weavejig migrate` converts the project's own configuration, and the score is the share of its files for which WeaveJig then reports exactly what the other tool reports with the original. This is the goal measured directly: one tool in the place of another, on a real project, with the project's own rules.

- Build the scoring harness first: one command that prints these scores.
- Keep a held-out set of codebases that is never used during development.
- Reimplement from documentation and observed behaviour. Do not translate the reference tools' source (Checkstyle is LGPL).

## Non-goals

- Analysis that needs the types of the whole program (Error Prone, NullAway). Some rules look up what a file declares and the JDK's own classes, which WeaveJig knows; where that does not tell, they report nothing. There is never a classpath to set up.
- Kotlin and other JVM languages
- Building or dependency management

## Status

Early development. Scores are from `cargo xtask score --set dev`, over 15 codebases and about 29,400 files that are used during development.

| Part | Where it stands |
|---|---|
| Parser | Java 25. Agrees with `javac` on all 29,419 files, and on all but 9 after one token of each is dropped, doubled or replaced. |
| Formatter | All but 2 of 29,361 files come out identical to google-java-format 2.0.0, and the same after their whitespace is scrambled. Documentation comments in Markdown (`///`) are formatted too. |
| Linter | Over 520 [rules](docs/rules.md), which mirror 236 of Checkstyle's 241 checks and 293 of PMD's 300 rules and take the same options. 99.99% of diagnostics match Checkstyle's, and 99.7% match PMD's, apart from three PMD rules that [need JUnit](docs/scoring.md) to work. |
| Command line | `check`, `format`, `rules`, `migrate`, and a language server; text, JSON, SARIF, GitHub and Checkstyle XML output. |

The 7 held-out codebases, about 9,700 files, score nearly the same: 9,734 of 9,738 files are formatted identically, and 99.9% of diagnostics match Checkstyle's and 99.5% PMD's.

On four cores, Kafka's 6,156 files take 1.7 seconds to check with the default rules, 20 with all of them, and 5.5 to format.

## Installation

With [Homebrew](https://brew.sh), on macOS and Linux:

```bash
brew install weavefoundry/tap/weavejig
```

Or download the binary for Linux, macOS or Windows from the [latest release](https://github.com/weavefoundry/weavejig/releases/latest).

With Rust, from source:

```bash
cargo install --locked --git https://github.com/weavefoundry/weavejig weavejig
```

## Usage

```bash
weavejig check                      # lint the current directory
weavejig check --fix src/           # apply fixes
weavejig check --diff               # show what `--fix` would change
weavejig check --select all         # every rule, not only the default ones
weavejig check --output-format json # diagnostics for tools
weavejig format                     # format in place
weavejig format --check             # exit 1 if anything would change
weavejig format --diff              # show what would change
weavejig format --lines 10:20 A.java # only these lines
weavejig rules                      # list the lint rules
weavejig rules pmd:errorprone       # those that mirror one of PMD's categories
weavejig rules magic-number         # describe one, by its id or by Checkstyle's or PMD's name for it
weavejig migrate checkstyle.xml     # print a weavejig.toml that does what a Checkstyle configuration does
weavejig server                     # run as a language server
weavejig completions bash           # print a script that completes commands in a shell
```

Directories are searched for `.java` files, skipping anything in `.gitignore`. In place of files, `-` is standard input; `--stdin-filename` says which file it is the text of, for the configuration, the rules about file names and the report:

```bash
weavejig format - --stdin-filename src/Foo.java < src/Foo.java
```

Exit status: `0` nothing to report, `1` problems found or files need formatting, `2` WeaveJig could not do what was asked.

`weavejig check` can also write [JSON, SARIF, GitHub annotations and Checkstyle's XML](docs/output.md).

### Editors

`weavejig server` speaks the Language Server Protocol on standard input and output: diagnostics as you type, a quick fix for each that has one, a `source.fixAll.weavejig` action, and formatting of a file or a selection. It uses the nearest `weavejig.toml` above each file. In Neovim, for one:

```lua
vim.lsp.config("weavejig", {
  cmd = { "weavejig", "server" },
  filetypes = { "java" },
  root_markers = { "weavejig.toml", ".git" },
})
vim.lsp.enable("weavejig")
```

### Git hooks and CI

For [pre-commit](https://pre-commit.com), with `weavejig` on the `PATH`:

<!-- x-release-please-start-version -->

```yaml
repos:
  - repo: https://github.com/weavefoundry/weavejig
    rev: v0.1.0
    hooks:
      - id: weavejig-format
      - id: weavejig-check
```

<!-- x-release-please-end -->

On GitHub Actions, `weavejig check --output-format github` puts each problem on the line of the pull request it is about.

### Configuration

WeaveJig reads the nearest `weavejig.toml` in the current directory or above it. Without one, it formats in Google style and runs the rules that are on by default.

```toml
exclude = ["**/generated/**"]

[format]
style = "google" # or "aosp"

[lint]
extend-select = ["magic-number", "pmd:errorprone"]
ignore = ["avoid-star-import"]

[lint.per-file-ignores]
"**/src/test/**" = ["magic-number"]

[lint.rules.magic-number]
ignore-numbers = [-1, 0, 1, 2, 100]
```

- [Configuration](docs/configuration.md): every key, and how to suppress a diagnostic in the source
- [Rules](docs/rules.md): what each rule reports, and its options
- [Coming from other tools](docs/migrating.md): what `weavejig migrate` carries over

### What the formatter may change

The formatter never changes anything but whitespace, import order, the wrapping of comments, the splitting of long string literals, the indentation of text blocks, the order of modifier keywords, which imports there are and whether a few tokens that do nothing are there: it checks its own output against the input, and refuses to write a file if any token would differ or any comment would gain or lose text. A string literal may only become, or be merged from, literals joined by `+` whose text, put together, is the same. A text block may only be re-indented, or have its closing delimiter moved to a line of its own behind a `\`: the string the compiler reads from it must be the same. Modifier keywords may only trade places with keywords not separated from them by an annotation. An import may only go if nothing in the output uses its simple name, or if it imports from `java.lang` or the file's own package; any other wildcard import always stays. The tokens that may go are the `;` of an empty statement in a block or of an empty declaration, the `()` of an annotation without values, and the parentheses around a single lambda parameter that has no type.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md), and [docs/scoring.md](docs/scoring.md) for how the scores are made.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in WeaveJig by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
