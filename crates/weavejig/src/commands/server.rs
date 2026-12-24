//! `weavejig server`: the Language Server Protocol, as far as a linter and
//! formatter needs it.
//!
//! Messages are read on a thread of their own, so that a file is linted once
//! after a burst of changes and not once for each.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use weavejig::config::{self, Loaded, PerFileIgnores, SelectionOverrides};
use weavejig::edits;
use weavejig::files::{self, Exclude};
use weavejig_formatter::{FormatError, format};
use weavejig_linter::{Diagnostic, Edit, RuleSet, Severity, Source, fix_all, lint};
use weavejig_syntax::{LineIndex, TextRange, TextSize};

use super::{EXIT_ERROR, EXIT_OK};

const METHOD_NOT_FOUND: i32 = -32601;
const REQUEST_FAILED: i32 = -32803;
const FIX_ALL: &str = "source.fixAll.weavejig";

pub fn run(config: Option<PathBuf>) -> Result<u8> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        // The end of the input ends the channel, and with it the server.
        while let Ok(Some(message)) = read_message(&mut input) {
            if sender.send(message).is_err() {
                break;
            }
        }
    });
    let mut server = Server {
        config,
        utf8: false,
        documents: HashMap::new(),
        settings: HashMap::new(),
        shut_down: false,
    };
    server.serve(&receiver)
}

/// Reads one message, or `None` at the end of the input.
fn read_message(input: &mut impl BufRead) -> Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = Some(value.trim().parse::<u64>()?);
        }
    }
    let length = length.context("a message without a `Content-Length`")?;
    let mut body = Vec::new();
    if input.take(length).read_to_end(&mut body)? as u64 != length {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&body)?))
}

fn send(message: &Value) -> Result<()> {
    let body = message.to_string();
    let mut out = std::io::stdout().lock();
    write!(out, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    out.flush()?;
    Ok(())
}

struct Document {
    text: String,
    version: Value,
}

/// What a configuration file says, kept until the file changes.
struct Settings {
    modified: Option<SystemTime>,
    loaded: Loaded,
    rules: RuleSet,
    per_file_ignores: PerFileIgnores,
    exclude: Exclude,
}

struct Server {
    /// The configuration file to use for every document, if one was named.
    config: Option<PathBuf>,
    /// Whether columns are counted in bytes; in UTF-16 code units if not.
    utf8: bool,
    /// The open documents, by URI.
    documents: HashMap<String, Document>,
    /// By configuration file, or by directory where there is none.
    settings: HashMap<PathBuf, Settings>,
    shut_down: bool,
}

impl Server {
    fn serve(&mut self, messages: &Receiver<Value>) -> Result<u8> {
        // Documents that changed since they were last linted.
        let mut changed: HashSet<String> = HashSet::new();
        while let Ok(first) = messages.recv() {
            let mut next = Some(first);
            while let Some(message) = next {
                if message["method"] == "exit" {
                    return Ok(if self.shut_down { EXIT_OK } else { EXIT_ERROR });
                }
                self.handle(&message, &mut changed)?;
                next = messages.try_recv().ok();
            }
            for uri in changed.drain() {
                self.publish(&uri)?;
            }
        }
        Ok(EXIT_OK)
    }

    fn handle(&mut self, message: &Value, changed: &mut HashSet<String>) -> Result<()> {
        // Without a method it is an answer, and nothing was asked.
        let Some(method) = message["method"].as_str() else {
            return Ok(());
        };
        let params = &message["params"];
        let Some(id) = message.get("id") else {
            self.notification(method, params, changed);
            return Ok(());
        };
        let answer = super::guarded(method, || self.request(method, params));
        send(&match answer {
            Ok(Some(result)) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Ok(None) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": METHOD_NOT_FOUND, "message": format!("no such method: {method}") },
            }),
            Err(error) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": REQUEST_FAILED, "message": format!("{error:#}") },
            }),
        })
    }

    fn notification(&mut self, method: &str, params: &Value, changed: &mut HashSet<String>) {
        let document = &params["textDocument"];
        let uri = document["uri"].as_str().unwrap_or_default().to_string();
        match method {
            "textDocument/didOpen" => {
                let text = document["text"].as_str().unwrap_or_default().to_string();
                let version = document["version"].clone();
                self.documents
                    .insert(uri.clone(), Document { text, version });
                changed.insert(uri);
            }
            "textDocument/didChange" => {
                // Every change is the whole text, which is what was asked for
                // when the server started.
                let text = params["contentChanges"]
                    .as_array()
                    .and_then(|changes| changes.last()?["text"].as_str());
                if let (Some(open), Some(text)) = (self.documents.get_mut(&uri), text) {
                    open.text = text.to_string();
                    open.version = document["version"].clone();
                    changed.insert(uri);
                }
            }
            "textDocument/didClose" => {
                self.documents.remove(&uri);
                // Linting it once more clears what was reported.
                changed.insert(uri);
            }
            "workspace/didChangeWatchedFiles" | "workspace/didChangeConfiguration" => {
                changed.extend(self.documents.keys().cloned());
            }
            _ => {}
        }
    }

    /// `None` for a method the server does not have.
    fn request(&mut self, method: &str, params: &Value) -> Result<Option<Value>> {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
        Ok(Some(match method {
            "initialize" => self.initialize(params),
            "shutdown" => {
                self.shut_down = true;
                Value::Null
            }
            "textDocument/formatting" => self.format(uri, None)?,
            "textDocument/rangeFormatting" => self.format(uri, Some(&params["range"]))?,
            "textDocument/codeAction" => self.code_actions(uri, params)?,
            _ => return Ok(None),
        }))
    }

    fn initialize(&mut self, params: &Value) -> Value {
        self.utf8 = params["capabilities"]["general"]["positionEncodings"]
            .as_array()
            .is_some_and(|encodings| encodings.iter().any(|encoding| encoding == "utf-8"));
        json!({
            "capabilities": {
                "positionEncoding": if self.utf8 { "utf-8" } else { "utf-16" },
                // The whole text on every change.
                "textDocumentSync": { "openClose": true, "change": 1 },
                "documentFormattingProvider": true,
                "documentRangeFormattingProvider": true,
                "codeActionProvider": { "codeActionKinds": ["quickfix", FIX_ALL] },
            },
            "serverInfo": { "name": "weavejig", "version": env!("CARGO_PKG_VERSION") },
        })
    }

    fn settings(&mut self, path: Option<&Path>) -> Result<&Settings> {
        let start = match path.and_then(Path::parent) {
            Some(parent) => parent.to_path_buf(),
            None => std::env::current_dir()?,
        };
        let file = self.config.clone().or_else(|| config::find(&start));
        let modified = file
            .as_ref()
            .and_then(|file| fs::metadata(file).ok()?.modified().ok());
        let key = file.clone().unwrap_or_else(|| start.clone());
        let fresh = self
            .settings
            .get(&key)
            .is_some_and(|settings| settings.modified == modified);
        if !fresh {
            let loaded = config::load(file.as_deref(), &start)?;
            let rules = loaded.config.rules(&SelectionOverrides::default())?;
            let settings = Settings {
                modified,
                rules: rules.with_base_dir(&loaded.root),
                per_file_ignores: loaded.config.per_file_ignores(&loaded.root)?,
                exclude: Exclude::new(&loaded.root, &loaded.config.exclude)?,
                loaded,
            };
            self.settings.insert(key.clone(), settings);
        }
        Ok(&self.settings[&key])
    }

    /// The document's text and the rules for it, or `None` if it is not open
    /// or not to be touched.
    fn document(&mut self, uri: &str) -> Result<Option<(String, Option<PathBuf>, RuleSet)>> {
        let Some(document) = self.documents.get(uri) else {
            return Ok(None);
        };
        let text = document.text.clone();
        let path = files::from_uri(uri);
        let settings = self.settings(path.as_deref())?;
        let Some(file) = &path else {
            let rules = settings.rules.clone();
            return Ok(Some((text, path, rules)));
        };
        if settings.exclude.matches(file) {
            return Ok(None);
        }
        let rules = settings
            .rules
            .without(&settings.per_file_ignores.for_path(file));
        Ok(Some((text, path, rules)))
    }

    fn publish(&mut self, uri: &str) -> Result<()> {
        let utf8 = self.utf8;
        let found = super::guarded(uri, || {
            Ok(match self.document(uri)? {
                Some((text, path, rules)) => {
                    let lines = Lines::new(&text, utf8);
                    lint(Source::new(&text, path.as_deref()), &rules)
                        .iter()
                        .map(|diagnostic| lines.diagnostic(diagnostic))
                        .collect()
                }
                None => Vec::new(),
            })
        });
        let diagnostics = found.unwrap_or_else(|error| {
            // Most likely a mistake in the configuration.
            let message = format!("weavejig: {error:#}");
            let start = json!({ "line": 0, "character": 0 });
            vec![json!({
                "range": { "start": start, "end": start },
                "severity": 1,
                "source": "weavejig",
                "message": message,
            })]
        });
        let mut params = json!({ "uri": uri, "diagnostics": diagnostics });
        if let Some(document) = self.documents.get(uri) {
            params["version"] = document.version.clone();
        }
        send(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": params,
        }))
    }

    fn format(&mut self, uri: &str, range: Option<&Value>) -> Result<Value> {
        let Some((text, path, _)) = self.document(uri)? else {
            return Ok(Value::Null);
        };
        let options = self
            .settings(path.as_deref())?
            .loaded
            .config
            .format_options(None);
        let formatted = match format(&text, &options) {
            Ok(formatted) => formatted,
            // The diagnostics say so already, and half-written code is what
            // an editor has most of the time.
            Err(FormatError::Syntax(_)) => return Ok(Value::Null),
            Err(error) => bail!("{error}"),
        };
        let edits = match range {
            None => edits::between(&text, &formatted),
            Some(range) => {
                let line = |place: &str| range[place]["line"].as_u64().unwrap_or(0) as u32 + 1;
                let (first, mut last) = (line("start"), line("end"));
                // A selection of whole lines ends at the start of the next.
                if first < last && range["end"]["character"] == 0 {
                    last -= 1;
                }
                edits::layout_edits(&text, &formatted, &[(first, last)])
            }
        };
        Ok(Lines::new(&text, self.utf8).edits(&edits))
    }

    fn code_actions(&mut self, uri: &str, params: &Value) -> Result<Value> {
        let Some((text, path, rules)) = self.document(uri)? else {
            return Ok(Value::Null);
        };
        let wanted = |kind: &str| match params["context"]["only"].as_array() {
            Some(only) => only.iter().filter_map(Value::as_str).any(|only| {
                // Asking for `source` is asking for `source.fixAll`.
                kind.strip_prefix(only)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            }),
            None => kind != FIX_ALL,
        };
        let source = Source::new(&text, path.as_deref());
        let lines = Lines::new(&text, self.utf8);
        let mut actions = Vec::new();
        if wanted("quickfix") {
            let range = lines.range(&params["range"]);
            for diagnostic in lint(source, &rules) {
                let Some(fix) = &diagnostic.fix else {
                    continue;
                };
                if diagnostic.range.intersect(range).is_none() {
                    continue;
                }
                actions.push(json!({
                    "title": format!("{} ({})", sentence(&fix.description), diagnostic.rule),
                    "kind": "quickfix",
                    "diagnostics": [lines.diagnostic(&diagnostic)],
                    "edit": { "changes": { uri: lines.edits(&fix.edits) } },
                }));
            }
        }
        if wanted(FIX_ALL) {
            let fixed = fix_all(source, &rules).text;
            let edits = edits::between(&text, &fixed);
            if !edits.is_empty() {
                actions.push(json!({
                    "title": "Fix all problems WeaveJig can fix",
                    "kind": FIX_ALL,
                    "edit": { "changes": { uri: lines.edits(&edits) } },
                }));
            }
        }
        Ok(json!(actions))
    }
}

/// With its first letter in upper case.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Turns offsets into positions as the client counts them, and back.
struct Lines<'a> {
    text: &'a str,
    index: LineIndex,
    utf8: bool,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str, utf8: bool) -> Lines<'a> {
        Lines {
            text,
            index: LineIndex::new(text),
            utf8,
        }
    }

    fn width(&self, c: char) -> usize {
        if self.utf8 {
            c.len_utf8()
        } else {
            c.len_utf16()
        }
    }

    fn position(&self, offset: TextSize) -> Value {
        let line = self.index.line_col(self.text, offset).line;
        let start = self.index.line_range(self.text, line).start();
        let before = &self.text[TextRange::new(start, offset.max(start))];
        let character: usize = before.chars().map(|c| self.width(c)).sum();
        json!({ "line": line - 1, "character": character })
    }

    fn offset(&self, position: &Value) -> TextSize {
        let line = position["line"].as_u64().unwrap_or(0) as u32 + 1;
        let range = self.index.line_range(self.text, line);
        let mut left = position["character"].as_u64().unwrap_or(0) as usize;
        let mut offset = range.start();
        for c in self.text[range].chars() {
            if left < self.width(c) {
                break;
            }
            left -= self.width(c);
            offset += TextSize::of(c);
        }
        offset
    }

    fn range(&self, range: &Value) -> TextRange {
        let (start, end) = (self.offset(&range["start"]), self.offset(&range["end"]));
        TextRange::new(start.min(end), start.max(end))
    }

    fn edits(&self, edits: &[Edit]) -> Value {
        let edits: Vec<Value> = edits
            .iter()
            .map(|edit| {
                json!({
                    "range": self.range_of(edit.range),
                    "newText": edit.replacement,
                })
            })
            .collect();
        json!(edits)
    }

    fn range_of(&self, range: TextRange) -> Value {
        json!({ "start": self.position(range.start()), "end": self.position(range.end()) })
    }

    fn diagnostic(&self, diagnostic: &Diagnostic) -> Value {
        let severity = match diagnostic.severity {
            Severity::Error => 1,
            Severity::Warning => 2,
            Severity::Info => 3,
        };
        json!({
            "range": self.range_of(diagnostic.range),
            "severity": severity,
            "code": diagnostic.rule,
            "source": "weavejig",
            "message": diagnostic.message,
        })
    }
}
