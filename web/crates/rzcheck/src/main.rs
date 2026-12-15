//! Loads the exported dataset exactly like the browser worker, seals it, and verifies:
//! all tables are present, every example query runs as guest, and write attempts fail.

use std::path::PathBuf;
use std::time::Instant;

use rzcore::gallery::GALLERY;
use rzcore::{Kb, Manifest, Source};

struct Files(PathBuf);

impl Source for Files {
    async fn text(&self, path: &str) -> Result<String, String> {
        let p = self.0.join(path);
        tokio::fs::read_to_string(&p)
            .await
            .map_err(|e| format!("{}: {e}", p.display()))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rzapp/public/data"));
    let dir = dir.canonicalize().unwrap_or(dir);
    println!("Dataset: {}", dir.display());

    let t0 = Instant::now();
    let mut kb = match Kb::open().await {
        Ok(kb) => kb,
        Err(e) => fail(&format!("open database: {e}")),
    };
    let (manifest, tables): (Manifest, _) = match kb
        .load(&Files(dir), |p| {
            if p.file.ends_with("manifest.json") {
                println!("  {} ({} B)", p.file, p.total_bytes);
            }
        })
        .await
    {
        Ok(x) => x,
        Err(e) => fail(&format!("load dataset: {e}")),
    };
    println!(
        "loaded in {:.2} s, version {}",
        t0.elapsed().as_secs_f64(),
        manifest.version
    );
    for (t, n) in &tables {
        println!("  {t:<12} {n}");
    }
    let expected = [
        ("person", 617u64),
        ("episode", 1120),
        ("appeared_in", 1029),
        ("assessment", 1231),
        ("stance", 2011),
    ];
    for (t, n) in expected {
        if tables.get(t).copied() != Some(n) {
            fail(&format!(
                "table {t}: {} instead of {n} records",
                tables.get(t).copied().unwrap_or(0)
            ));
        }
    }

    if let Err(e) = kb.seal().await {
        fail(&format!("seal: {e}"));
    }
    println!("sealed (guest, SELECT only)");

    let mut failed = 0;
    for (i, (title, sql)) in GALLERY.iter().enumerate() {
        let r = kb.query(sql).await;
        match r.first_error() {
            Some(e) => {
                failed += 1;
                println!("  x {}. {title}: {e}", i + 1);
            }
            None => {
                let n = match &r.statements.last().map(|s| &s.result) {
                    Some(serde_json::Value::Array(a)) => format!("{} rows", a.len()),
                    Some(serde_json::Value::Null) => "NONE".into(),
                    Some(_) => "1 value".into(),
                    None => "empty".into(),
                };
                println!("  ok {}. {title} ({n})", i + 1);
            }
        }
    }
    if failed > 0 {
        fail(&format!("{failed} example queries failed"));
    }

    // A write attempt denied by table permissions yields no result ([] or
    // NONE) but no error. So we compare the dataset fingerprint before/after.
    let before = snapshot(&kb).await;
    let probes = [
        "CREATE person CONTENT { name: \"Should not exist\", status: \"n.e.\" };",
        "UPDATE person SET name = \"changed\";",
        "DELETE person;",
        "RELATE person:`ahmad_mansour`->appeared_in->episode:`e_697bbfba65c54ec9195f2062`;",
        "DEFINE TABLE probe SCHEMAFULL;",
        "REMOVE TABLE person;",
    ];
    for q in probes {
        let r = kb.query(q).await;
        let refused = match r.first_error() {
            Some(_) => true,
            None => r.statements.iter().all(|s| match &s.result {
                serde_json::Value::Null => true,
                serde_json::Value::Array(a) => a.is_empty(),
                _ => false,
            }),
        };
        if !refused {
            fail(&format!("write attempt returned data: {q}"));
        }
        println!("  ok denied: {q}");
    }
    let after = snapshot(&kb).await;
    if before != after {
        fail(&format!(
            "write attempts changed the dataset:\n  before: {before}\n  after:  {after}"
        ));
    }
    let n = after
        .get(0)
        .and_then(|v| v.get("n"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    if n != 617 {
        fail(&format!("person count after write attempts: {n}"));
    }
    println!("done: {n} persons unchanged.");
}

/// A fingerprint of the dataset: count and sums of the three axes.
async fn snapshot(kb: &Kb) -> serde_json::Value {
    let r = kb
        .query(
            "SELECT count() AS n, math::sum(lr) AS lr, math::sum(ki) AS ki, math::sum(la) AS la \
             FROM person GROUP ALL;",
        )
        .await;
    match r.into_last() {
        Ok(v) => v,
        Err(e) => fail(&format!("Bestandsaufnahme: {e}")),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("FEHLER: {msg}");
    std::process::exit(1);
}
