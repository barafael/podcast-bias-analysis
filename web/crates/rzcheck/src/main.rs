//! Loads the exported dataset exactly like the browser worker and verifies:
//! all tables are present, every example query runs as guest, and write attempts fail.

use std::path::PathBuf;
use std::time::Instant;

use rzcore::gallery::GALLERY;
use rzcore::{Kb, Manifest, Phase, Source, TABLES, queries};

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
    let (kb, loader) = match Kb::open().await {
        Ok(x) => x,
        Err(e) => fail(&format!("open database: {e}")),
    };
    // Maps are shown while the details still load, so their queries run at that point, too.
    let (signal, usable) = tokio::sync::oneshot::channel();
    let mut signal = Some(signal);
    let files = Files(dir.clone());
    let load = loader.load(&files, move |p| {
        if p.phase == Phase::Details
            && let Some(s) = signal.take()
        {
            let _ = s.send(());
        }
    });
    let early = async {
        if usable.await.is_err() {
            return vec![];
        }
        let manifest: Manifest =
            serde_json::from_str(&Files(dir).text("manifest.json").await.unwrap_or_default())
                .unwrap_or_else(|e| fail(&format!("manifest: {e}")));
        let mut out = vec![];
        for (title, sql) in queries::samples(&manifest.podcasts) {
            // `person` and `agreement` read tables of `Phase::Details`, which the app waits for.
            if title.starts_with("person") || title == "agreement" || title.ends_with("narrowed") {
                continue;
            }
            let r = kb.query(&sql).await.into_last();
            out.push((title, sql, r));
        }
        let _ = kb
            .query("DELETE standing; CREATE person CONTENT { name: 'Mallory' };")
            .await;
        out
    };
    let (loaded, early) = tokio::join!(load, early);
    let (manifest, tables): (Manifest, _) = match loaded {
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
    for f in manifest.files.iter().filter(|f| f.records > 0) {
        let table = f
            .path
            .trim_start_matches("data/")
            .trim_end_matches(".surql");
        if tables.get(table).copied() != Some(f.records) {
            fail(&format!(
                "table {table}: {:?} instead of {} records",
                tables.get(table),
                f.records
            ));
        }
    }

    if early.is_empty() {
        fail("no queries ran while loading");
    }
    for (title, sql, before) in early {
        if before.is_err() || before != kb.query(&sql).await.into_last() {
            fail(&format!("{title}: different result while loading"));
        }
        println!("  ok while loading: {title}");
    }

    let mut failed = 0;
    let gallery = GALLERY.iter().map(|(t, q)| (t.to_string(), q.to_string()));
    for (title, sql) in queries::samples(&manifest.podcasts)
        .into_iter()
        .chain(gallery)
    {
        let r = kb.query(&sql).await;
        let ms = r.ms;
        match r.into_last() {
            Err(e) => {
                failed += 1;
                println!("  x {title}: {e}");
            }
            Ok(v) => {
                let n = match &v {
                    serde_json::Value::Array(a) => format!("{} rows", a.len()),
                    serde_json::Value::Null => "NONE".into(),
                    _ => "1 value".into(),
                };
                println!("  ok {title} ({n}, {ms:.0} ms)");
                if std::env::var_os("RZCHECK_DUMP").is_some() {
                    println!("{v}");
                }
            }
        }
    }
    if failed > 0 {
        fail(&format!("{failed} queries failed"));
    }

    // A write attempt denied by table permissions yields no result ([] or
    // NONE) but no error. So we compare the dataset fingerprint before/after.
    let before = snapshot(&kb).await;
    let probes = [
        "CREATE person CONTENT { name: \"Should not exist\" };",
        "UPDATE person SET name = \"changed\";",
        "UPDATE standing SET hd = 0;",
        "DELETE standing;",
        "DELETE publication;",
        "DELETE audit;",
        "DELETE person;",
        "RELATE person:ahmad_mansour->hosts->podcast:ronzheimer;",
        "DEFINE TABLE probe SCHEMAFULL;",
        "DEFINE FUNCTION OVERWRITE fn::current_standing($p: any) { RETURN NONE; };",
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
    println!("done: dataset unchanged.");
}

/// A fingerprint of the dataset: rows per table and the sums of the three axes.
async fn snapshot(kb: &Kb) -> serde_json::Value {
    let counts: String = TABLES
        .iter()
        .map(|t| format!("{t}: count(SELECT id FROM {t}), "))
        .collect();
    let q = format!(
        "RETURN {{ {counts} names: crypto::md5(<string>(SELECT VALUE name FROM person ORDER BY name)), \
         axes: (SELECT math::sum(lr) AS lr, math::sum(hd) AS hd, math::sum(ki) AS ki, math::sum(la) AS la, math::sum(ip) AS ip, math::sum(ur) AS ur FROM standing GROUP ALL)[0] }};"
    );
    match kb.query(&q).await.into_last() {
        Ok(v) => v,
        Err(e) => fail(&format!("snapshot: {e}")),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("FEHLER: {msg}");
    std::process::exit(1);
}
