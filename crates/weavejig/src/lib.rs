//! What the `weavejig` command is made of, as a library: reading
//! `weavejig.toml`, finding files, the shape of the JSON output, and
//! turning the configuration of other tools into WeaveJig's.
//!
//! The scoring harness uses this to run WeaveJig as the command would.

pub mod config;
pub mod edits;
pub mod files;
pub mod migrate;
pub mod output;
pub mod reference;
