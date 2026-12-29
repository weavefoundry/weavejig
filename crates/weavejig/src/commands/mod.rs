//! What each subcommand does.

pub mod check;
pub mod format;
pub mod migrate;
pub mod rules;
pub mod server;

use std::cell::RefCell;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use anyhow::{Context, Error, Result, anyhow, bail};
use similar::TextDiff;

/// Nothing to report.
pub const EXIT_OK: u8 = 0;
/// Problems were found, or files need formatting.
pub const EXIT_FINDINGS: u8 = 1;
/// WeaveJig could not do what was asked.
pub const EXIT_ERROR: u8 = 2;

/// What standard input is called when it is not given a name.
const STDIN: &str = "<stdin>";

/// One path, `-`, stands for standard input. It is also what is read if there
/// are no paths but a name for it.
fn is_stdin(paths: &[PathBuf], stdin_filename: Option<&Path>) -> Result<bool> {
    let is_stdin = matches!(paths, [path] if path == Path::new("-"));
    if !is_stdin && stdin_filename.is_some() {
        bail!("`--stdin-filename` is for standard input, and cannot be used with other paths");
    }
    Ok(is_stdin)
}

fn read_stdin() -> Result<String> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .context("cannot read standard input")?;
    decode(bytes).context("cannot read standard input")
}

fn read(path: &Path) -> Result<String> {
    let bytes = fs::read(path).map_err(Error::from);
    bytes
        .and_then(decode)
        .with_context(|| format!("cannot read {}", path.display()))
}

/// The text that a file has as UTF-8, or where it is something else.
fn decode(bytes: Vec<u8>) -> Result<String> {
    String::from_utf8(bytes).map_err(|error| {
        let at = error.utf8_error().valid_up_to();
        let bytes = error.as_bytes();
        let line = bytes[..at].iter().filter(|byte| **byte == b'\n').count() + 1;
        anyhow!("it is not UTF-8: byte 0x{:02X} on line {line}", bytes[at])
    })
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// Writes to standard output. That no one reads it to the end, as with
/// `| head`, is not an error.
pub fn print(text: &str) -> Result<()> {
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(error).context("cannot write to standard output")
        }
        _ => Ok(()),
    }
}

/// The change from `old` to `new` as a unified diff.
fn diff(file: &str, old: &str, new: &str) -> String {
    TextDiff::from_lines(old, new)
        .unified_diff()
        .header(file, file)
        .to_string()
}

thread_local! {
    /// While [`guarded`] runs something on this thread: where it panicked.
    static PANIC: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
}

/// Has panics inside of [`guarded`] recorded instead of printed.
pub fn catch_panics() {
    let print = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let guarded = PANIC.with_borrow_mut(|panic| match panic {
            Some(place) => {
                *place = info.location().map(ToString::to_string);
                true
            }
            None => false,
        });
        if !guarded {
            print(info);
        }
    }));
}

/// Runs `work`, which is about one file, so that a bug that makes it panic
/// costs that file and not the others.
fn guarded<T>(file: &str, work: impl FnOnce() -> Result<T>) -> Result<T> {
    PANIC.set(Some(None));
    let result = catch_unwind(AssertUnwindSafe(work));
    let place = PANIC.take().flatten();
    result.unwrap_or_else(|_| {
        let place = place.map_or(String::new(), |place| format!(" at {place}"));
        Err(anyhow!(
            "{file}: weavejig crashed{place}; this is a bug, please report it"
        ))
    })
}
