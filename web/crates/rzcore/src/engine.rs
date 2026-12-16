//! The corpus runs as SurrealDB 3.3 in memory. [`Kb::open`] starts it with root authentication and
//! a random password that never leaves the process, [`Kb::load`] runs the corpus files as root, and
//! [`Kb::seal`] drops to an anonymous guest session for good. Every table grants only `select`
//! (../schema.surql), so visitor writes are no-ops and schema statements are refused.

use std::time::Duration;

use surrealdb::Surreal;
use surrealdb::engine::local::{Db, Mem};
use surrealdb::opt::Config;
use surrealdb::opt::auth::Root;
use surrealdb::opt::capabilities::Capabilities;
use surrealdb::types::Value;
use web_time::Instant;

use crate::{Manifest, Phase, Progress, QueryResult, StatementResult, Tables};

const NS: &str = "gaestekarte";
const DB: &str = "personen";

/// The tables the corpus defines; counted once after loading.
pub const TABLES: [&str; 9] = [
    "person",
    "standing",
    "stance",
    "publication",
    "wrote",
    "podcast",
    "hosts",
    "episode",
    "appeared_in",
];

/// Statements per request while loading the data files (one `CREATE` per line).
const LINES_PER_BATCH: usize = 100;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Db(#[from] surrealdb::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Source(String),
    #[error("statement {number}: {source}")]
    Statement {
        number: usize,
        source: surrealdb::Error,
    },
    #[error("{path}: {source}")]
    File { path: String, source: Box<Error> },
    #[error("the database is sealed")]
    Sealed,
}

/// Where the dataset files come from: `fetch` in the browser, the file system natively.
#[allow(async_fn_in_trait)]
pub trait Source {
    async fn text(&self, path: &str) -> Result<String, String>;
}

pub struct Kb {
    db: Surreal<Db>,
    sealed: bool,
}

fn random_password() -> String {
    let mut b = [0u8; 24];
    getrandom::fill(&mut b).expect("random bytes");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn ms_since(t0: Instant) -> f64 {
    t0.elapsed().as_secs_f64() * 1e3
}

impl Kb {
    pub async fn open() -> Result<Self, Error> {
        let root = Root {
            username: "root".into(),
            password: random_password(),
        };
        let caps = Capabilities::default()
            .with_guest_access(true)
            .with_scripting(false);
        let cfg = Config::new()
            .user(root.clone())
            .capabilities(caps)
            .query_timeout(Duration::from_secs(60));
        let db = Surreal::new::<Mem>(cfg).await?;
        db.signin(root).await?;
        let kb = Kb { db, sealed: false };
        kb.exec(&format!(
            "DEFINE NAMESPACE IF NOT EXISTS {NS}; USE NS {NS}; DEFINE DATABASE IF NOT EXISTS {DB};"
        ))
        .await?;
        kb.db.use_ns(NS).use_db(DB).await?;
        Ok(kb)
    }

    /// Run the manifest's files in order as root, then count the tables.
    pub async fn load<S: Source>(
        &self,
        src: &S,
        mut progress: impl FnMut(Progress),
    ) -> Result<(Manifest, Tables), Error> {
        if self.sealed {
            return Err(Error::Sealed);
        }
        let manifest: Manifest =
            serde_json::from_str(&src.text("manifest.json").await.map_err(Error::Source)?)?;

        let total_bytes = manifest.files.iter().map(|f| f.bytes).sum();
        let mut done_bytes = 0;
        progress(Progress::new(Phase::Data, 0, total_bytes));
        let mut texts = Vec::with_capacity(manifest.files.len());
        for f in &manifest.files {
            texts.push(src.text(&f.path).await.map_err(Error::Source)?);
            done_bytes += f.bytes;
            progress(Progress::new(Phase::Data, done_bytes, total_bytes));
        }

        let total_records = manifest.files.iter().map(|f| f.records).sum();
        let mut done_records = 0;
        progress(Progress::new(Phase::Records, 0, total_records));
        for (f, text) in manifest.files.iter().zip(texts) {
            let in_file = |e| Error::File {
                path: f.path.clone(),
                source: Box::new(e),
            };
            if f.records == 0 {
                if !text.trim().is_empty() {
                    self.exec(&text).await.map_err(in_file)?;
                }
                continue;
            }
            let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
            for chunk in lines.chunks(LINES_PER_BATCH) {
                self.exec(&chunk.join("\n")).await.map_err(in_file)?;
                done_records += chunk.len() as u64;
                progress(Progress::new(Phase::Records, done_records, total_records));
            }
        }
        let mut tables = Tables::new();
        for t in TABLES {
            let mut r = self
                .db
                .query(format!("SELECT count() AS n FROM `{t}` GROUP ALL;"))
                .await?;
            let json = r.take::<Value>(0)?.into_json_value();
            let n = json
                .as_array()
                .and_then(|a| a.first())
                .and_then(|o| o.get("n"))
                .and_then(|n| n.as_u64())
                .unwrap_or(0);
            tables.insert(t.to_string(), n);
        }
        Ok((manifest, tables))
    }

    /// Drop to an anonymous guest session for good: from here on the database is read-only.
    pub async fn seal(&mut self) -> Result<(), Error> {
        self.db.invalidate().await?;
        self.sealed = true;
        Ok(())
    }

    async fn exec(&self, q: &str) -> Result<(), Error> {
        let mut r = self.db.query(q).await?;
        match r.take_errors().into_iter().min_by_key(|(i, _)| *i) {
            Some((i, source)) => Err(Error::Statement {
                number: i + 1,
                source,
            }),
            None => Ok(()),
        }
    }

    /// Run a visitor's query (any number of statements). Refuses to run before [`Kb::seal`].
    pub async fn query(&self, q: &str) -> QueryResult {
        if !self.sealed {
            return QueryResult::loading();
        }
        self.run(q).await
    }

    async fn run(&self, q: &str) -> QueryResult {
        let t0 = Instant::now();
        let mut r = match self.db.query(q).await {
            Ok(r) => r,
            Err(e) => {
                return QueryResult {
                    ms: ms_since(t0),
                    ..QueryResult::failed(e.to_string())
                };
            }
        };
        let n = r.num_statements();
        let mut errors = r.take_errors();
        let statements = (0..n)
            .map(|i| {
                let result = match errors.remove(&i) {
                    Some(e) => Err(e),
                    None => r.take::<Value>(i),
                };
                match result {
                    Ok(v) => StatementResult {
                        result: v.into_json_value(),
                        error: None,
                    },
                    Err(e) => StatementResult {
                        result: serde_json::Value::Null,
                        error: Some(e.to_string()),
                    },
                }
            })
            .collect();
        QueryResult {
            ms: ms_since(t0),
            statements,
            error: None,
        }
    }
}
