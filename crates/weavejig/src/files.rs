//! Finding the Java files to work on.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use ignore::WalkBuilder;
use ignore::overrides::{Override, OverrideBuilder};

/// The absolute form of `path`, with `.` and `..` resolved by name alone
/// (without following symbolic links).
pub(crate) fn absolute(path: &Path) -> std::io::Result<PathBuf> {
    let mut out = PathBuf::new();
    for component in std::path::absolute(path)?.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

/// How reports write a path: with `/` between its parts on every system, as
/// configurations do.
pub fn name(path: &Path) -> String {
    let name = path.display().to_string();
    if cfg!(windows) {
        name.replace('\\', "/")
    } else {
        name
    }
}

/// The path of a `file:` URI.
pub fn from_uri(uri: &str) -> Option<PathBuf> {
    let path = uri.strip_prefix("file://")?;
    let path = &path[path.find('/')?..];
    let mut bytes = Vec::with_capacity(path.len());
    let mut rest = path.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        let digits = after.get(..2).filter(|_| byte == b'%');
        let escaped = digits
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        bytes.push(escaped.unwrap_or(byte));
        rest = if escaped.is_some() {
            &after[2..]
        } else {
            after
        };
    }
    let path = String::from_utf8(bytes).ok()?;
    // `/C:/dir`
    let drive = path.as_bytes().get(2) == Some(&b':');
    Some(PathBuf::from(if cfg!(windows) && drive {
        &path[1..]
    } else {
        &path[..]
    }))
}

/// The paths the configuration leaves out.
#[derive(Clone)]
pub struct Exclude {
    root: PathBuf,
    globs: Override,
}

impl Exclude {
    /// The globs are relative to `config_root`, where the configuration is,
    /// not to the current directory.
    pub fn new(config_root: &Path, globs: &[String]) -> Result<Exclude> {
        let root = absolute(config_root)?;
        let mut overrides = OverrideBuilder::new(&root);
        for glob in globs {
            // In an override, a leading `!` means "ignore".
            overrides
                .add(&format!("!{glob}"))
                .with_context(|| format!("invalid `exclude` pattern `{glob}`"))?;
        }
        Ok(Exclude {
            root,
            globs: overrides.build()?,
        })
    }

    /// Whether a file is left out, by itself or with a directory it is in.
    pub fn matches(&self, file: &Path) -> bool {
        absolute(file).is_ok_and(|file| self.matches_within(&file, false))
    }

    /// Whether a directory is left out, by itself or with one it is in. One
    /// that is not below the configuration is not: it may be around it.
    fn matches_dir(&self, dir: &Path) -> bool {
        absolute(dir)
            .is_ok_and(|dir| dir.starts_with(&self.root) && self.matches_within(&dir, true))
    }

    fn matches_within(&self, whole: &Path, is_dir: bool) -> bool {
        whole
            .ancestors()
            .take_while(|path| *path != self.root)
            .any(|path| {
                let is_dir = is_dir || path != whole;
                self.globs.matched(path, is_dir).is_ignore()
            })
    }

    fn matches_entry(&self, path: &Path, is_dir: bool) -> bool {
        absolute(path).is_ok_and(|path| self.globs.matched(path, is_dir).is_ignore())
    }
}

/// Expands `paths` into Java files, without what is excluded. Directories are
/// walked, honouring `.gitignore`; files named explicitly are included
/// whatever their extension.
pub fn discover(paths: &[PathBuf], exclude: &Exclude) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() {
            if !exclude.matches(path) {
                files.push(path.clone());
            }
            continue;
        }
        if !path.exists() {
            anyhow::bail!("no such file or directory: {}", path.display());
        }
        if exclude.matches_dir(path) {
            continue;
        }
        let globs = exclude.clone();
        let walk = WalkBuilder::new(path)
            .filter_entry(move |entry| {
                let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
                !globs.matches_entry(entry.path(), is_dir)
            })
            .build();
        for entry in walk {
            let entry = entry?;
            let is_java = entry.path().extension().is_some_and(|ext| ext == "java");
            if is_java && entry.file_type().is_some_and(|kind| kind.is_file()) {
                // `./Foo.java` reads better as `Foo.java`.
                let path = entry.path().strip_prefix("./").unwrap_or(entry.path());
                files.push(path.to_path_buf());
            }
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}
