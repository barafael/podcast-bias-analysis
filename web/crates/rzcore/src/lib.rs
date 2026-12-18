//! The corpus core, shared by the browser worker, the native checker (`rzcheck`) and the app.
//!
//! Without features this crate is only the protocol between app and worker: the dataset manifest,
//! loading progress, query results and messages ([`Request`], [`Reply`]). The `engine` feature adds
//! [`Kb`], the corpus in in-memory SurrealDB (see `engine.rs`); the `web` feature adds the browser
//! fetch shared by app and worker (see `web.rs`).
//!
//! Modelled on the Omdurman archive's `rgcore` and the bavovniatko knowledge-base explorer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(feature = "engine")]
mod engine;
#[cfg(feature = "engine")]
pub use engine::{Error, Kb, Loader, Source, TABLES};
#[cfg(feature = "web")]
pub mod web;

pub mod gallery;
pub mod queries;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
    /// Statements in the file, one per line (0 for the schema).
    pub records: u64,
}

/// A podcast as the navigation needs it, before the database is up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodcastEntry {
    pub key: String,
    pub name: String,
}

/// `data/manifest.json`, written by `db.py export`. Files are listed in load order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub version: String,
    /// Date of the newest standing, `YYYY-MM-DD`.
    pub as_of: String,
    pub podcasts: Vec<PodcastEntry>,
    pub files: Vec<FileEntry>,
}

/// The steps of loading, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Downloading the WebAssembly engine (bytes; reported by `rzworker_loader.js`).
    Engine,
    /// Starting the engine.
    Start,
    /// Downloading the dataset (bytes).
    Data,
    /// Inserting what the maps need (records).
    Records,
    /// Inserting the rest (records). Maps already work.
    Details,
}

/// Loading progress within one step. `total` is 0 when unknown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub phase: Phase,
    pub done: u64,
    pub total: u64,
    /// The engine came from the browser's cache.
    #[serde(default)]
    pub cached: bool,
}

impl Progress {
    pub fn new(phase: Phase, done: u64, total: u64) -> Self {
        Progress {
            phase,
            done,
            total,
            cached: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatementResult {
    pub result: Value,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub ms: f64,
    pub statements: Vec<StatementResult>,
    /// Set when the query as a whole failed (e.g. a parse error).
    pub error: Option<String>,
}

impl QueryResult {
    pub fn failed(error: impl Into<String>) -> Self {
        QueryResult {
            ms: 0.0,
            statements: vec![],
            error: Some(error.into()),
        }
    }

    pub fn loading() -> Self {
        Self::failed("die Datenbank lädt noch")
    }

    pub fn first_error(&self) -> Option<&str> {
        self.error
            .as_deref()
            .or_else(|| self.statements.iter().find_map(|s| s.error.as_deref()))
    }

    /// The last statement's result, or the first error.
    pub fn into_last(self) -> Result<Value, String> {
        if let Some(e) = self.first_error() {
            return Err(e.to_string());
        }
        Ok(self
            .statements
            .into_iter()
            .last()
            .map(|s| s.result)
            .unwrap_or(Value::Null))
    }
}

/// App → worker: run a query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub query: String,
}

/// Worker → app.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Reply {
    Progress(Progress),
    Ready {
        manifest: Manifest,
        tables: BTreeMap<String, u64>,
        ms: f64,
    },
    Failed {
        error: String,
    },
    Result {
        id: u64,
        result: QueryResult,
    },
}

/// Counts per table, as the worker reports them once loaded.
pub type Tables = BTreeMap<String, u64>;
