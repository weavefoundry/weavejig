# Contributing

- **Commits:** one-line [Conventional Commits](https://www.conventionalcommits.org/), with no scope and under 60 characters (e.g. `feat: add one-statement-per-line rule`).
- **Branches:** the same format, with `/` after the type (e.g. `feat/add-one-statement-per-line-rule`).
- **PR titles:** the same format as commits, since PRs are squash merged using the title as the commit message. CI checks it, because the types decide the [next version](#releases).

Contributions are licensed as WeaveJig is, under [MIT or Apache-2.0](README.md#license).

## Building and testing

Requires Rust 1.88 or newer. Scoring also needs JDK 25 or newer.

```bash
cargo test --workspace
```

```bash
cargo xtask score
```

```bash
cargo xtask robustness
```

The last checks what must hold for any input: nothing panics, formatting settles, and fixes come to an end and leave valid Java, each rule's alone and all together. It uses the smoke corpus, and copies of its files with a token changed or comments put in at random; `--set dev --every 20` takes one file in twenty of the development corpus. Copies that fail are kept in `.weavejig/robustness`.

That fixed code also compiles is for `cargo xtask fixes`, which takes a JDK and the development corpus: it runs `javac` on every source directory before and after all fixes, and lists the errors that are new. `--rule use-diamond-operator` applies the fixes of one rule only. A directory that compiles without errors, which may take the libraries given with `--class-path`, also has its class files compared: a fix that is not meant to change what the code does should leave them the same.

To see what each pass of fixing does to a file:

```bash
cargo run -p weavejig-linter --example fixes -- File.java rule-id
```

## Layout

| Path | What |
|---|---|
| `crates/weavejig-syntax` | Lexer, parser and lossless syntax tree |
| `crates/weavejig-formatter` | Syntax tree → layout document → text |
| `crates/weavejig-linter` | Lint rules and fixes, one module per rule |
| `crates/weavejig` | The command-line binary, and as a library what it is made of: configuration, `migrate`, output formats |
| `xtask` | The scoring harness and the robustness checks |
| `scoring.toml` | Pinned reference tools (google-java-format, Checkstyle, PMD) and corpus |
| `docs/` | The documentation; the list of rules in `docs/rules.md` is generated |
| `reference/` | The `javac` parse helper the harness runs |
| `corpus/smoke/` | A small in-repository corpus |
| `corpus/smoke/lint/` | Hand-written probes that trip every lint rule: `checks/`, `javadoc/` and `takeover/` for Checkstyle's, `pmd/` for PMD's |

## Adding a lint rule

Rules are written from the reference tools' documentation and from what they are seen to do, not from their source.

1. Add a module in `crates/weavejig-linter/src/rules/` with a unit struct implementing `Rule` and a `static META`, built with `RuleMeta::new(id, summary)` and then `.checkstyle(..)` or `.pmd(..)`, `.fixable()`, `.opt_in()` and `.options(..)` as they apply. A rule that looks at nodes implements `check_node`, and says in `kinds` which kinds of node it is to be called for; one that looks at the whole file implements `check_file`. A rule mirrors both tools only where they agree; where they draw the line differently, each gets a rule, and the PMD one, opt-in, is named after PMD's rule in kebab case. `crate::ast` has helpers for reading the tree, `crate::javadoc` takes a Javadoc comment apart, `crate::scope` finds how a name is declared, and `crate::layout` has what the rules about layout share (the lines and columns of tokens, Checkstyle's names for them, edits that move whitespace); the rule's `Context` has the types of the file's expressions (`crate::types`), its text, path and lines, its Javadoc comments, and the rule's options.
2. List it in `ALL` in `rules/mod.rs`, which is sorted by id.
3. Add code that trips the rule, and code that nearly does, to a probe in `corpus/smoke/lint/`. Where the documentation leaves a case open, running the reference tool on a probe settles it.
4. Run `cargo xtask score --part linter` and `cargo xtask score --set dev --part linter --rule <id>`, and compare with the reference until they agree.
5. Record what the probes now report (see `corpus/smoke/lint/README.md`), run `cargo xtask docs` to add the rule to `docs/rules.md`, and add cases to `crates/weavejig-linter/tests/rules.rs`, to the `tests/pmd_*.rs` file of its family, or to `tests/layout.rs` for a rule about layout, for its fix and options. For each option of a rule that mirrors a Checkstyle check, add a setting to `xtask/src/variants.rs`. For a fix, apply it to a copy of a dev codebase and run both tools on the result: they should agree on what is left, and the reference should still be able to read every comment.
6. If a Checkstyle property does not become the option of the same name in kebab case, or takes Checkstyle's token names, say so in the tables at the top of `crates/weavejig/src/migrate.rs`; for PMD properties, in `PMD_ALIASES` there. A rule that is a Checkstyle check only with other options than its defaults, as `unused-local-variable` is, names the check with `.checkstyle_configured(..)` and has those options in `checkstyle_options` there. A PMD rule that cannot be written without types goes in `PMD_TYPE_RULES` in `crates/weavejig-linter/src/lib.rs`, so that coverage and `migrate` can say so.

## Changing the formatter

Formatting rules live in `crates/weavejig-formatter/src/format.rs`; a node kind without a rule is laid out on one line by the spacing table in `spacing.rs`. Javadoc is reflowed in `javadoc.rs` and text blocks are re-indented in `textblock.rs`, both while printing, when the column they land on is known. Long string literals are split after layout, in `strings.rs`.

Where the documentation of google-java-format does not say what it does, find out by running it on a small probe, and keep the probe as a reference fixture. Fixtures in `crates/weavejig-formatter/tests/fixtures/` record current output so that changes show up in review; see the README there.

## Dependencies

A release passes on the license notices of the libraries in the binary, which `cargo xtask notices <DIR>` collects. It fails for a library whose license is not listed in `xtask/src/notices.rs`, so that somebody reads it first, and for one that comes without its notice.

## Releases

[release-please](https://github.com/googleapis/release-please) does the releases, from the commits on `main`. Once CI has passed there, it opens or updates a pull request with the next version and its part of `CHANGELOG.md`. Merging that pull request is the release: when CI has passed on the merge, the release workflow tags it, builds the binaries for Linux, macOS and Windows, publishes them as a GitHub release, and pushes the formula to [weavefoundry/homebrew-tap](https://github.com/weavefoundry/homebrew-tap).

- **Version:** before 1.0, `feat` and anything breaking (`!`) raise the minor version, and `fix`, `perf` and `revert` the patch version. Other types make no release on their own, and are not in the changelog.
- **By hand:** change neither the version nor `CHANGELOG.md`. The formula is made from `packaging/homebrew/weavejig.rb.in`.
- **If a release stops partway:** run the failed jobs again. Until everything is built, the release is a draft that only maintainers see.
- **Secrets:** both are the organization's. `RELEASE_TOKEN` writes contents and pull requests here; with GitHub's own token instead, CI would not run on the release pull request. `HOMEBREW_TAP_TOKEN` pushes to the tap; without it, the workflow only warns, and the formula has to be copied from the release.
