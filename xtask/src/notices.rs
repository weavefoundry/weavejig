//! The notices of the libraries that end up in the binary, which their
//! licenses ask to go wherever the binary does.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::manifest::repo_root;

/// The licenses that the libraries may have, as they write them. Each allows
/// a binary to be passed on with no more than its notice. Another one has to
/// be read before it is listed here.
const KNOWN_LICENSES: &[&str] = &[
    "(MIT OR Apache-2.0) AND Unicode-3.0",
    "Apache-2.0",
    "Apache-2.0 OR MIT",
    "Apache-2.0/MIT",
    "MIT",
    "MIT OR Apache-2.0",
    "Unlicense OR MIT",
    "Unlicense/MIT",
];

/// The notices that crates leave out, from their repositories. The one that
/// `libmimalloc-sys` has is for the C library in it.
const MISSING: &[(&str, &str)] = &[("libmimalloc-sys", MIMALLOC), ("mimalloc", MIMALLOC)];

const MIMALLOC: &str = include_str!("../notices/mimalloc.txt");

const MUSL: &str = include_str!("../notices/musl.txt");

/// The file of a Rust toolchain that has the notices of the standard library.
const RUST_NOTICES: &str = "share/doc/rust/COPYRIGHT-library.html";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    /// `None` for the crates of this repository.
    source: Option<String>,
    manifest_path: PathBuf,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    pkg: String,
    dep_kinds: Vec<DependencyKind>,
}

#[derive(Deserialize)]
struct DependencyKind {
    /// `None` for a normal dependency, rather than one of tests or of the
    /// build script.
    kind: Option<String>,
}

/// Writes the notices for the binary for `target`, by default this machine,
/// into the directory `out`.
pub fn write(target: Option<String>, out: &Path) -> Result<()> {
    let target = match target {
        Some(target) => target,
        None => host()?,
    };
    let metadata = output(
        Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .args(["metadata", "--format-version", "1", "--locked"])
            .args(["--filter-platform", &target])
            .current_dir(repo_root()),
    )?;
    let mut notices = Vec::new();
    for package in libraries(serde_json::from_str(&metadata)?)? {
        for text in texts(&package)? {
            notices.push((format!("{} {}", package.name, package.version), text));
        }
    }
    if target.contains("musl") {
        notices.push(("musl".to_string(), MUSL.to_string()));
    }

    let rust = output(Command::new("rustc").args(["--print", "sysroot"]))?;
    let rust = Path::new(rust.trim()).join(RUST_NOTICES);
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("THIRD-PARTY-NOTICES.txt"), render(&notices))?;
    std::fs::copy(&rust, out.join("RUST-NOTICES.html"))
        .with_context(|| format!("cannot copy {}", rust.display()))?;
    Ok(())
}

fn output(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("cannot run {command:?}"))?;
    ensure!(
        output.status.success(),
        "{command:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

/// The target that the compiler builds for unless told otherwise.
fn host() -> Result<String> {
    let version = output(Command::new("rustc").arg("-vV"))?;
    version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::to_string)
        .context("`rustc -vV` names no host")
}

/// The crates that the `weavejig` binary is built with, by name.
fn libraries(metadata: Metadata) -> Result<Vec<Package>> {
    let nodes: HashMap<&str, &Node> = metadata
        .resolve
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let binary = metadata
        .packages
        .iter()
        .find(|package| package.name == "weavejig" && package.source.is_none())
        .context("there is no package `weavejig`")?;
    let mut used: BTreeSet<&str> = BTreeSet::new();
    let mut next = vec![binary.id.as_str()];
    while let Some(id) = next.pop() {
        if !used.insert(id) {
            continue;
        }
        let normal = nodes[id].deps.iter().filter(|dependency| {
            dependency
                .dep_kinds
                .iter()
                .any(|dependency| dependency.kind.is_none())
        });
        next.extend(normal.map(|dependency| dependency.pkg.as_str()));
    }
    let used: BTreeSet<String> = used.into_iter().map(str::to_string).collect();
    let mut libraries: Vec<Package> = metadata
        .packages
        .into_iter()
        .filter(|package| package.source.is_some() && used.contains(&package.id))
        .collect();
    libraries.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    Ok(libraries)
}

/// The notices of a crate. Where it offers a choice of licenses that MIT is
/// part of, those under MIT, which is the shortest.
fn texts(package: &Package) -> Result<Vec<String>> {
    let name = &package.name;
    let license = package.license.as_deref().unwrap_or("no license");
    if !KNOWN_LICENSES.contains(&license) {
        bail!(
            "`{name}` is under {license}, which is not in the list in {}",
            file!()
        );
    }
    let dir = package
        .manifest_path
        .parent()
        .context("a manifest is in a directory")?;
    let mut files = Vec::new();
    find_notices(dir, &mut files)?;
    files.sort();
    let is = |file: &Path, word: &str| file_name(file).contains(word);
    if files.iter().any(|file| is(file, "MIT")) {
        files.retain(|file| {
            !["APACHE", "UNLICENSE", "COPYING"]
                .iter()
                .any(|other| is(file, other))
        });
    }
    let mut texts = files
        .iter()
        .map(|file| {
            std::fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))
        })
        .collect::<Result<Vec<String>>>()?;
    let missing = MISSING.iter().find(|(crate_name, _)| crate_name == name);
    texts.extend(missing.map(|(_, text)| text.to_string()));
    ensure!(
        !texts.is_empty(),
        "`{name}` comes without a notice; add the one of its repository to {}",
        file!()
    );
    Ok(texts)
}

/// In capitals, since crates write it in every way.
fn file_name(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().to_uppercase()
}

/// Finds the notices in a crate, with those of code it has copies of.
fn find_notices(dir: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            find_notices(&path, found)?;
            continue;
        }
        let name = file_name(&path);
        let is_notice = ["LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"]
            .iter()
            .any(|word| name.contains(word));
        let is_code = [".RS", ".C", ".H", ".PY", ".SH"]
            .iter()
            .any(|extension| name.ends_with(extension));
        if is_notice && !is_code {
            found.push(path);
        }
    }
    Ok(())
}

/// The notices as one text, with each of them once.
fn render(notices: &[(String, String)]) -> String {
    let mut by_text: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (library, text) in notices {
        let text = text.replace("\r\n", "\n");
        let libraries = by_text
            .entry(text.trim_matches('\n').to_string())
            .or_default();
        if !libraries.contains(&library.as_str()) {
            libraries.push(library);
        }
    }
    let mut sections: Vec<(Vec<&str>, String)> = by_text
        .into_iter()
        .map(|(text, libraries)| (libraries, text))
        .collect();
    sections.sort();
    let mut out = "\
WeaveJig is built with the libraries below, and passed on under the licenses
that follow their names. The notices of Rust's standard library are in
RUST-NOTICES.html.
"
    .to_string();
    for (libraries, text) in sections {
        let line = "=".repeat(78);
        let _ = write!(
            out,
            "\n{line}\n{}\n{line}\n\n{text}\n",
            libraries.join("\n")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_notice_is_there_once() {
        let notice = |library: &str, text: &str| (library.to_string(), text.to_string());
        let text = render(&[
            notice("a 1.0", "Copyright A\n"),
            notice("b 1.0", "Copyright B\n"),
            notice("c 1.0", "\nCopyright A\r\n"),
        ]);
        assert_eq!(text.matches("Copyright A").count(), 1);
        assert!(text.contains("\na 1.0\nc 1.0\n="), "{text}");
        assert!(text.contains("\nb 1.0\n="), "{text}");
    }

    #[test]
    fn a_license_nobody_has_read_is_refused() {
        let package = Package {
            id: String::new(),
            name: "strict".to_string(),
            version: "1.0.0".to_string(),
            license: Some("GPL-3.0-only".to_string()),
            source: None,
            manifest_path: PathBuf::from("Cargo.toml"),
        };
        let error = texts(&package).unwrap_err().to_string();
        assert!(error.contains("`strict` is under GPL-3.0-only"), "{error}");
    }
}
