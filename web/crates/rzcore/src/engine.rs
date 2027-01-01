//! The corpus runs as SurrealDB 3.3 in memory. [`Kb::open`] starts it and returns two sessions: the
//! [`Kb`] itself, an anonymous guest that answers visitors' queries, and a [`Loader`] with root
//! rights (and a random password that never leaves the process), which fills the database and is
//! then dropped. Every table grants only `select` (schema.surql), so visitor writes are no-ops and
//! schema statements are refused.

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
pub const TABLES: [&str; 12] = [
    "round",
    "decision",
    "person",
    "standing",
    "stance",
    "audit",
    "publication",
    "wrote",
    "podcast",
    "hosts",
    "episode",
    "appeared_in",
];

/// Loaded after everything else, because the maps do not need them.
const DETAILS: [&str; 5] = ["publication", "stance", "audit", "decision", "wrote"];

/// Records per request while loading the data files (one `CREATE` or `RELATE` per line).
const LINES_PER_BATCH: usize = 50;

/// One `INSERT` for a batch of export lines, which loads faster than running them one by one.
/// `None` if a line does not look like the export; the lines then run as they are.
fn bulk_insert(lines: &[&str]) -> Option<String> {
    let table = |id: &str| id.split_once(':').map(|(t, _)| t.to_string());
    let (mut target, mut relation) = (None, false);
    let mut rows = Vec::with_capacity(lines.len());
    for line in lines {
        let (id, row) = if let Some(rest) = line.strip_prefix("CREATE ") {
            let (id, content) = rest.split_once(" CONTENT {")?;
            (id, format!("{{ id: {id}, {}", content.strip_suffix(';')?))
        } else {
            let rest = line.strip_prefix("RELATE ")?.strip_suffix(';')?;
            let (edge, content) = match rest.split_once(" CONTENT {") {
                Some((edge, content)) => (edge, content),
                None => (rest, " }"),
            };
            let (from, rest) = edge.split_once("->")?;
            let (id, to) = rest.split_once("->")?;
            relation = true;
            (id, format!("{{ id: {id}, in: {from}, out: {to}, {content}"))
        };
        let t = table(id)?;
        if *target.get_or_insert_with(|| t.clone()) != t {
            return None;
        }
        rows.push(row);
    }
    let kind = if relation { "RELATION " } else { "" };
    Some(format!(
        "INSERT {kind}INTO {} [{}] RETURN NONE;",
        target?,
        rows.join(",\n")
    ))
}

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
}

/// Where the dataset files come from: `fetch` in the browser, the file system natively.
#[allow(async_fn_in_trait)]
pub trait Source {
    async fn text(&self, path: &str) -> Result<String, String>;
    /// Called between batches of [`Phase::Details`], to let waiting queries run.
    async fn pause(&self) {}
}

/// The guest session: read-only from the start.
pub struct Kb {
    db: Surreal<Db>,
}

/// The root session that loads the dataset.
pub struct Loader {
    db: Surreal<Db>,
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
    pub async fn open() -> Result<(Kb, Loader), Error> {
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
        let loader = Loader { db };
        loader
            .exec(&format!(
                "DEFINE NAMESPACE IF NOT EXISTS {NS}; USE NS {NS}; DEFINE DATABASE IF NOT EXISTS {DB};"
            ))
            .await?;
        loader.db.use_ns(NS).use_db(DB).await?;
        // A clone is a session of its own.
        let db = loader.db.clone();
        db.invalidate().await?;
        Ok((Kb { db }, loader))
    }

    /// Run a visitor's query (any number of statements).
    pub async fn query(&self, q: &str) -> QueryResult {
        run(&self.db, q).await
    }
}

/// Any number of statements, each with its result or error.
async fn run(db: &Surreal<Db>, q: &str) -> QueryResult {
    let t0 = Instant::now();
    let mut r = match db.query(q).await {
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

impl Loader {
    /// Run the manifest's files as root, then count the tables. The [`DETAILS`] come last, as
    /// [`Phase::Details`]: from its first report on, every query that does not use them gives its
    /// final result.
    pub async fn load<S: Source>(
        &self,
        src: &S,
        mut progress: impl FnMut(Progress),
    ) -> Result<(Manifest, Tables), Error> {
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

        let (details, first): (Vec<_>, Vec<_>) = manifest
            .files
            .iter()
            .zip(&texts)
            .partition(|(f, _)| DETAILS.iter().any(|t| f.path == format!("data/{t}.surql")));
        for (phase, files) in [(Phase::Records, first), (Phase::Details, details)] {
            let total = files.iter().map(|(f, _)| f.records).sum();
            let mut done = 0;
            progress(Progress::new(phase, 0, total));
            if phase == Phase::Details {
                src.pause().await;
            }
            for (f, text) in files {
                let in_file = |e| Error::File {
                    path: f.path.clone(),
                    source: Box::new(e),
                };
                if f.records == 0 {
                    if !text.trim().is_empty() {
                        self.exec(text).await.map_err(in_file)?;
                    }
                    continue;
                }
                let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
                for chunk in lines.chunks(LINES_PER_BATCH) {
                    let sql = bulk_insert(chunk).unwrap_or_else(|| chunk.join("\n"));
                    self.exec(&sql).await.map_err(in_file)?;
                    done += chunk.len() as u64;
                    progress(Progress::new(phase, done, total));
                    if phase == Phase::Details {
                        src.pause().await;
                    }
                }
            }
        }
        let mut tables = Tables::new();
        for t in TABLES {
            let mut r = self
                .db
                .query(format!("SELECT count() AS n FROM `{t}` GROUP ALL;"))
                .await?;
            // A table that an older export does not define yet counts as empty.
            let json = r
                .take::<Value>(0)
                .map(Value::into_json_value)
                .unwrap_or_default();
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

    /// Run statements as root. Native tools (xtask) keep the loader to change the data; the
    /// browser drops it after loading.
    pub async fn query(&self, q: &str) -> QueryResult {
        run(&self.db, q).await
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
}
