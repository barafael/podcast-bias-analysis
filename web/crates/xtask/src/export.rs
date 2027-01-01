//! The text export: one file per table, one `CREATE`/`RELATE` per record, sorted by id, plus
//! `manifest.json`. The format is the one `db.py export` wrote (byte for byte), so the history in
//! git stays readable and the website loads it unchanged.

use std::fmt::Write as _;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::store::Store;

/// Load order: records before the records and relations that link to them. `round` and
/// `decision` are left out of the export while they are empty, which keeps older exports as they are.
pub const TABLES: [&str; 12] = [
    "round",
    "podcast",
    "person",
    "episode",
    "publication",
    "standing",
    "stance",
    "audit",
    "decision",
    "appeared_in",
    "hosts",
    "wrote",
];
const RELATIONS: [&str; 3] = ["appeared_in", "hosts", "wrote"];
/// Fields that hold a record link.
const LINKS: [&str; 6] = ["person", "podcast", "standing", "mentioned_in", "in", "out"];
/// Links whose field name means something else in other tables (`standing.round` is a string).
const TABLE_LINKS: [(&str, &str); 1] = [("decision", "round")];
const DATETIMES: [(&str, &str); 5] = [
    ("episode", "date"),
    ("standing", "assessed_at"),
    ("audit", "audited_at"),
    ("round", "applied_at"),
    ("decision", "decided_at"),
];
/// Computed by the schema; never written.
const COMPUTED: [(&str, &str); 1] = [("standing", "status")];

/// `person:abc`, `person:⟨abc⟩` or `person:`abc`` → `person:`abc``.
pub fn rid(v: &str) -> String {
    let (table, key) = v.split_once(':').unwrap_or((v, ""));
    let key = key.trim_matches(|c| c == '`' || c == '⟨' || c == '⟩');
    format!("{table}:`{key}`")
}

pub fn key_of(v: &str) -> &str {
    v.split_once(':')
        .map(|(_, k)| k.trim_matches(|c| c == '`' || c == '⟨' || c == '⟩'))
        .unwrap_or(v)
}

/// A float as Python's `repr` writes it (`1.0`, `0.35`, `1e-05`).
fn py_float(f: f64) -> String {
    if f == f.trunc() && f.abs() < 1e16 {
        return format!("{f:.1}");
    }
    let a = f.abs();
    if (1e-4..1e16).contains(&a) {
        return format!("{f}");
    }
    // Shortest round-trip digits in exponent form, exponent with at least two digits.
    let s = format!("{f:e}");
    let (m, e) = s.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    let sign = if e < 0 { "-" } else { "+" };
    format!("{m}e{sign}{:02}", e.abs())
}

/// `json.dumps(v, ensure_ascii=False)`: `", "` and `": "` as separators, keys in map order.
pub fn py_json(v: &Value) -> String {
    let mut out = String::new();
    write_py(&mut out, v);
    out
}

fn write_py(out: &mut String, v: &Value) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => write!(out, "{i}").unwrap(),
            (_, Some(u)) => write!(out, "{u}").unwrap(),
            _ => out.push_str(&py_float(n.as_f64().unwrap())),
        },
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_py(out, x);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push_str(": ");
                write_py(out, x);
            }
            out.push('}');
        }
    }
}

fn empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        _ => false,
    }
}

fn literal(table: &str, field: &str, v: &Value) -> String {
    if DATETIMES.contains(&(table, field)) {
        let s = v.as_str().unwrap_or_default();
        return format!("d{}", serde_json::to_string(&normal_datetime(s)).unwrap());
    }
    if (LINKS.contains(&field) || TABLE_LINKS.contains(&(table, field)))
        && let Some(s) = v.as_str()
    {
        return rid(s);
    }
    py_json(v)
}

/// `2026-12-06T12:58:57Z` however SurrealDB renders it (`…57.000Z`, `d'…'`).
fn normal_datetime(s: &str) -> String {
    let s = s
        .trim_start_matches("d'")
        .trim_start_matches("d\"")
        .trim_end_matches(['\'', '"']);
    match s.split_once('.') {
        Some((head, frac)) if frac.trim_end_matches('Z').chars().all(|c| c == '0') => {
            format!("{head}Z")
        }
        _ => s.to_string(),
    }
}

fn content(table: &str, row: &Map<String, Value>) -> String {
    let mut fields: Vec<_> = row
        .iter()
        .filter(|(k, v)| {
            !matches!(k.as_str(), "id" | "in" | "out")
                && !COMPUTED.contains(&(table, k.as_str()))
                && !empty(v)
        })
        .collect();
    fields.sort_by(|a, b| a.0.cmp(b.0));
    if fields.is_empty() {
        return "{}".into();
    }
    let parts: Vec<_> = fields
        .iter()
        .map(|(k, v)| format!("{k}: {}", literal(table, k, v)))
        .collect();
    format!("{{ {} }}", parts.join(", "))
}

/// One record as a statement of the export.
pub fn create(table: &str, row: &Map<String, Value>) -> String {
    let s = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or_default();
    let body = content(table, row);
    if RELATIONS.contains(&table) {
        let stmt = format!(
            "RELATE {}->{}->{}",
            rid(s("in")),
            rid(s("id")),
            rid(s("out"))
        );
        return if body == "{}" {
            format!("{stmt};")
        } else {
            format!("{stmt} CONTENT {body};")
        };
    }
    format!("CREATE {} CONTENT {body};", rid(s("id")))
}

pub struct Entry {
    pub path: String,
    pub text: String,
    pub records: u64,
}

pub async fn files(store: &Store) -> Result<Vec<Entry>, String> {
    let mut out = vec![Entry {
        path: "schema.surql".into(),
        text: store.schema.clone(),
        records: 0,
    }];
    let defined = store.query("INFO FOR DB;").await?.pop().unwrap_or_default();
    for table in TABLES {
        if defined["tables"].get(table).is_none() {
            continue;
        }
        let mut rows = store.select(&format!("SELECT * FROM {table};")).await?;
        // Tables that have no record yet are left out, so older exports stay as they are.
        if rows.is_empty() && matches!(table, "round" | "decision") {
            continue;
        }
        rows.sort_by_key(|a| id_str(a));
        let mut text = String::new();
        for r in &rows {
            let Value::Object(o) = r else { continue };
            let mut o = o.clone();
            if let Some(id) = o.get("id").and_then(Value::as_str) {
                o.insert("id".into(), Value::String(id.to_string()));
            }
            text.push_str(&create(table, &o));
            text.push('\n');
        }
        out.push(Entry {
            path: format!("data/{table}.surql"),
            text,
            records: rows.len() as u64,
        });
    }
    Ok(out)
}

fn id_str(v: &Value) -> String {
    // Python sorted the ids as SurrealDB's HTTP API returned them: `table:key`, key without brackets.
    let id = v.get("id").and_then(Value::as_str).unwrap_or_default();
    let (t, _) = id.split_once(':').unwrap_or((id, ""));
    format!("{t}:{}", key_of(id))
}

pub async fn manifest(store: &Store, entries: &[Entry]) -> Result<Value, String> {
    let mut h = Sha256::new();
    let mut files = vec![];
    for e in entries {
        h.update(e.path.as_bytes());
        h.update([0u8]);
        h.update(e.text.as_bytes());
        files
            .push(serde_json::json!({"path": e.path, "bytes": e.text.len(), "records": e.records}));
    }
    let podcasts = store
        .select("SELECT record::id(id) AS key, name, position FROM podcast ORDER BY position;")
        .await?
        .into_iter()
        .map(|p| serde_json::json!({"key": p["key"], "name": p["name"]}))
        .collect::<Vec<_>>();
    let as_of = store
        .select("SELECT VALUE assessed_at FROM standing ORDER BY assessed_at DESC LIMIT 1;")
        .await?
        .first()
        .and_then(Value::as_str)
        .map(|s| normal_datetime(s)[..10].to_string())
        .unwrap_or_default();
    let version: String = h
        .finalize()
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut m = Map::new();
    m.insert("format".into(), 2.into());
    m.insert("version".into(), version.into());
    m.insert("as_of".into(), as_of.into());
    m.insert("podcasts".into(), podcasts.into());
    m.insert("files".into(), files.into());
    Ok(Value::Object(m))
}

/// `json.dump(m, f, indent=1, ensure_ascii=False)` plus a newline.
pub fn manifest_text(m: &Value) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    serde::Serialize::serialize(m, &mut ser).unwrap();
    String::from_utf8(buf).unwrap() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_like_python() {
        assert_eq!(py_float(1.0), "1.0");
        assert_eq!(py_float(-0.35), "-0.35");
        assert_eq!(py_float(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(py_float(1e-5), "1e-05");
        assert_eq!(py_float(2.5e-7), "2.5e-07");
    }

    #[test]
    fn ids() {
        assert_eq!(rid("person:⟨a-b⟩"), "person:`a-b`");
        assert_eq!(key_of("person:`x`"), "x");
    }
}
