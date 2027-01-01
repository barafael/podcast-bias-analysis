//! The workspace and its database. The text export is the source of truth: every command loads it
//! into the in-memory SurrealDB that the website also uses, works there as root, and, if it changed
//! something, writes the export back. No server, no container, no size limit per request.

use std::path::{Path, PathBuf};

use rzcore::{Kb, Loader, Source};
use serde::Deserialize;
use serde_json::Value;

use crate::export;

/// `workspace.toml` in the workspace root. All paths are relative to it.
#[derive(Debug, Deserialize)]
pub struct Layout {
    /// The export (`manifest.json`, `schema.surql`, `data/`).
    pub data: PathBuf,
    /// The schema that is written into every export.
    pub schema: PathBuf,
    /// One folder per round.
    pub rounds: PathBuf,
    /// Podcast work: fetched feeds, guest-list batches, results and decisions.
    #[serde(default = "default_podcasts")]
    pub podcasts: PathBuf,
    /// The method per kind of round (research, rescore, text), copied into each new round.
    #[serde(default)]
    pub methods: std::collections::BTreeMap<String, PathBuf>,
}

fn default_podcasts() -> PathBuf {
    "podcasts".into()
}

pub struct Workspace {
    pub root: PathBuf,
    pub layout: Layout,
}

impl Workspace {
    /// The workspace given with `--workspace`, or the nearest folder upwards with a `workspace.toml`.
    pub fn find(given: Option<&Path>) -> Result<Workspace, String> {
        let start = match given {
            Some(p) => p.to_path_buf(),
            None => std::env::current_dir().map_err(|e| e.to_string())?,
        };
        let mut dir = start
            .canonicalize()
            .map_err(|e| format!("{}: {e}", start.display()))?;
        loop {
            let f = dir.join("workspace.toml");
            if f.exists() {
                let text =
                    std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                let layout = toml::from_str(&text).map_err(|e| format!("{}: {e}", f.display()))?;
                return Ok(Workspace { root: dir, layout });
            }
            if given.is_some() || !dir.pop() {
                return Err(format!(
                    "kein workspace.toml in {} oder darüber (neu anlegen: cargo xtask init DIR)",
                    start.display()
                ));
            }
        }
    }

    pub fn data(&self) -> PathBuf {
        self.root.join(&self.layout.data)
    }
    pub fn schema(&self) -> PathBuf {
        self.root.join(&self.layout.schema)
    }
    pub fn rounds(&self) -> PathBuf {
        self.root.join(&self.layout.rounds)
    }
    pub fn podcasts(&self) -> PathBuf {
        self.root.join(&self.layout.podcasts)
    }
    pub fn method(&self, kind: crate::round::Kind) -> Option<PathBuf> {
        self.layout
            .methods
            .get(kind.as_str())
            .map(|p| self.root.join(p))
    }
    /// A path for messages: relative to the workspace when it lies inside.
    pub fn show(&self, p: &Path) -> String {
        p.strip_prefix(&self.root)
            .unwrap_or(p)
            .display()
            .to_string()
    }
}

/// The export's files, except that the schema is the workspace's: a changed schema applies from the
/// first command on (and data that no longer fits it fails to load, which is what we want to know).
struct Files(PathBuf, PathBuf);

impl Source for Files {
    async fn text(&self, path: &str) -> Result<String, String> {
        let p = if path == "schema.surql" {
            self.1.clone()
        } else {
            self.0.join(path)
        };
        tokio::fs::read_to_string(&p)
            .await
            .map_err(|e| format!("{}: {e}", p.display()))
    }
}

/// The loaded database, with root rights.
pub struct Store {
    db: Loader,
    _guest: Kb,
    /// The workspace's schema (not the exported copy): it is applied on top, so schema changes
    /// take effect with the next export.
    pub schema: String,
}

impl Store {
    pub async fn open(ws: &Workspace) -> Result<Store, String> {
        let (guest, db) = Kb::open().await.map_err(|e| e.to_string())?;
        let schema = std::fs::read_to_string(ws.schema())
            .map_err(|e| format!("{}: {e}", ws.schema().display()))?;
        let data = ws.data();
        if data.join("manifest.json").exists() {
            db.load(&Files(data, ws.schema()), |_| {})
                .await
                .map_err(|e| format!("Export laden: {e}"))?;
        }
        let store = Store {
            db,
            _guest: guest,
            schema,
        };
        // One statement at a time, so an error names the definition.
        for stmt in statements(&store.schema) {
            store.exec(&stmt).await.map_err(|e| {
                format!(
                    "{}: {e}\n  in: {}",
                    ws.show(&ws.schema()),
                    stmt.lines().next().unwrap_or("")
                )
            })?;
        }
        Ok(store)
    }

    /// All statements' results, or the first error.
    pub async fn query(&self, q: &str) -> Result<Vec<Value>, String> {
        let r = self.db.query(q).await;
        if let Some(e) = r.first_error() {
            return Err(e.to_string());
        }
        Ok(r.statements.into_iter().map(|s| s.result).collect())
    }

    /// The last statement's result as a list.
    pub async fn select(&self, q: &str) -> Result<Vec<Value>, String> {
        match self.query(q).await?.pop() {
            Some(Value::Array(a)) => Ok(a),
            Some(Value::Null) | None => Ok(vec![]),
            Some(v) => Ok(vec![v]),
        }
    }

    pub async fn exec(&self, q: &str) -> Result<(), String> {
        self.query(q).await.map(|_| ())
    }

    /// All or nothing.
    pub async fn transaction(&self, stmts: &[String]) -> Result<(), String> {
        if stmts.is_empty() {
            return Ok(());
        }
        let r = self
            .exec(&format!(
                "BEGIN TRANSACTION;\n{}\nCOMMIT TRANSACTION;",
                stmts.join("\n")
            ))
            .await;
        if r.is_ok() {
            return r;
        }
        // The transaction only says that it failed. Find the statement: run them one by one on this
        // store, which the caller drops on error, so nothing of it reaches the export.
        for (i, st) in stmts.iter().enumerate() {
            if let Err(e) = self.exec(st).await {
                let short: String = st.chars().take(300).collect();
                return Err(format!(
                    "Anweisung {} von {} schlägt fehl: {e}\n  {short}",
                    i + 1,
                    stmts.len()
                ));
            }
        }
        r
    }

    /// Write the export. Returns its version and the records per table.
    pub async fn export(&self, ws: &Workspace) -> Result<(String, Vec<(String, u64)>), String> {
        let entries = export::files(self).await?;
        let m = export::manifest(self, &entries).await?;
        let out = ws.data();
        for e in &entries {
            write(&out.join(&e.path), &e.text)?;
        }
        // Tables that are no longer exported lose their file.
        for t in export::TABLES {
            let p = out.join(format!("data/{t}.surql"));
            if p.exists() && !entries.iter().any(|e| e.path == format!("data/{t}.surql")) {
                std::fs::remove_file(&p).map_err(|e| e.to_string())?;
            }
        }
        write(&out.join("manifest.json"), &export::manifest_text(&m))?;
        let counts = entries[1..]
            .iter()
            .map(|e| (e.path[5..e.path.len() - 6].to_string(), e.records))
            .collect();
        Ok((
            m["version"].as_str().unwrap_or_default().to_string(),
            counts,
        ))
    }

    /// Files whose content differs from what an export would write now.
    pub async fn stale(&self, ws: &Workspace) -> Result<Vec<String>, String> {
        let entries = export::files(self).await?;
        let m = export::manifest_text(&export::manifest(self, &entries).await?);
        let out = ws.data();
        let mut stale = vec![];
        for e in &entries {
            if std::fs::read_to_string(out.join(&e.path)).ok().as_deref() != Some(e.text.as_str()) {
                stale.push(e.path.clone());
            }
        }
        if std::fs::read_to_string(out.join("manifest.json"))
            .ok()
            .as_deref()
            != Some(m.as_str())
        {
            stale.push("manifest.json".into());
        }
        Ok(stale)
    }
}

/// The statements of a schema file: split after `;` at the end of a line, comments dropped.
fn statements(schema: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for line in schema.lines() {
        if line.trim_start().starts_with("--") {
            continue;
        }
        cur.push_str(line);
        cur.push('\n');
        if line.trim_end().ends_with(';') && !cur.trim().is_empty() {
            let depth = cur.matches('{').count() as i64 - cur.matches('}').count() as i64;
            if depth == 0 {
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// Write via a temporary file, so a failed run never leaves half a file.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let tmp = path.with_extension("tmp~");
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}
