//! A round: one folder, a fixed sequence of steps, every decision recorded with its reason.
//!
//! ```text
//! rounds/NAME/
//!   round.toml       kind, goal, rules, batch size, seed, date
//!   instructions.md  the method, copied in at `round new` (so the round keeps the one it used)
//!   base.jsonl       the standings as they were when the round started
//!   batches/         what the agents see, one file per batch
//!   results/         what they wrote back: the fields plus `changes` and `unsure`
//!   decisions.jsonl  explicit decisions (human or agent), one per line, always with a reason
//!   build.jsonl      the new standings (`round build`)
//!   log.jsonl        every command that changed the round
//!   README.md        summary, written by `round apply`
//! ```
//!
//! new → batches → (agents) → check → review → decide → build → apply. `status` tells the next step.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::Report;
use crate::export::{create, py_json};
use crate::record::{self, AXES, normalize, slug};
use crate::rules::{self, Rule};
use crate::store::{Store, Workspace, write};
use crate::util::{append_jsonl, now, read_jsonl, shuffle, timestamp, today, write_jsonl};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Web research: agents see name, identity and appearances, and return a full record.
    Research,
    /// Re-rate from the stored evidence only: values hidden, no web.
    Rescore,
    /// Change wording only: agents see and return evidence and note.
    Text,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Research => "research",
            Kind::Rescore => "rescore",
            Kind::Text => "text",
        }
    }

    /// The fields an agent may change.
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            Kind::Text => &["evidence", "note"],
            Kind::Rescore => &[
                "ki",
                "la",
                "hd",
                "ip",
                "ur",
                "confidence",
                "evidence",
                "note",
                "stances",
            ],
            Kind::Research => &[
                "identity",
                "identity_uncertain",
                "affiliation",
                "ki",
                "la",
                "hd",
                "ip",
                "ur",
                "confidence",
                "evidence",
                "note",
                "verified",
                "sources",
                "stances",
            ],
        }
    }

    fn web(self) -> bool {
        self == Kind::Research
    }

    /// Fields a result may leave out; the base value then stands (ip and ur: „nicht geprüft“).
    fn optional(self) -> &'static [&'static str] {
        match self {
            Kind::Text => &[],
            _ => &["ip", "ur"],
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub name: String,
    pub kind: Kind,
    pub goal: String,
    pub created: String,
    /// Date of the new standings (`assessed_at`); default: the day of `round apply`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Mechanical rules (cargo xtask rules), in order.
    #[serde(default)]
    pub rules: Vec<String>,
    pub batch_size: usize,
    pub seed: u64,
    /// Changes without a flag are accepted with the agent's reason; flagged ones need a decision.
    #[serde(default = "yes")]
    pub auto_accept: bool,
    /// Where instructions.md came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

fn yes() -> bool {
    true
}

pub struct Round {
    pub dir: PathBuf,
    pub cfg: Config,
}

impl Round {
    pub fn open(ws: &Workspace, name: &str) -> Result<Round, String> {
        let dir = ws.rounds().join(name);
        let p = dir.join("round.toml");
        let text = std::fs::read_to_string(&p)
            .map_err(|_| format!("Runde {name} gibt es nicht (cargo xtask round list)"))?;
        let cfg = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(Round { dir, cfg })
    }

    fn path(&self, p: &str) -> PathBuf {
        self.dir.join(p)
    }

    fn log(&self, event: &str, data: Value) -> Result<(), String> {
        append_jsonl(
            &self.path("log.jsonl"),
            &json!({"at": now(), "event": event, "data": data}),
        )
    }

    fn rules(&self) -> Result<Vec<&'static Rule>, String> {
        self.cfg.rules.iter().map(|r| rules::find(r)).collect()
    }

    fn base(&self) -> Result<Vec<Value>, String> {
        read_jsonl(&self.path("base.jsonl"))
    }

    fn batch_files(&self, dir: &str) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(self.path(dir))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        v.sort();
        v
    }

    fn batch_path(&self, n: usize) -> PathBuf {
        self.path(&format!("batches/batch_{n:02}.jsonl"))
    }

    fn result_path(&self, n: usize) -> PathBuf {
        self.path(&format!("results/batch_{n:02}.jsonl"))
    }

    fn decisions(&self) -> Result<Vec<Value>, String> {
        let p = self.path("decisions.jsonl");
        if p.exists() {
            read_jsonl(&p)
        } else {
            Ok(vec![])
        }
    }
}

// ------------------------------------------------------------------ new

pub struct NewArgs {
    pub kind: Kind,
    pub name: String,
    pub goal: String,
    pub select: Option<String>,
    pub people: Vec<String>,
    pub rules: Vec<String>,
    pub batch_size: usize,
    pub date: Option<String>,
    pub method: Option<PathBuf>,
}

pub async fn new(ws: &Workspace, a: NewArgs) -> Result<Report, String> {
    if !a
        .name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        || a.name.is_empty()
    {
        return Err("Name der Runde: nur Kleinbuchstaben und Ziffern, z. B. r12".into());
    }
    let dir = ws.rounds().join(&a.name);
    if dir.exists() {
        return Err(format!("{} gibt es schon", ws.show(&dir)));
    }
    if a.goal.trim().is_empty() {
        return Err("--goal: wozu die Runde dient, in einem Satz".into());
    }
    for r in &a.rules {
        rules::find(r)?;
    }
    if let Some(d) = &a.date {
        timestamp(d)?;
    }
    let store = Store::open(ws).await?;
    let used = store
        .select(&format!(
            "SELECT VALUE id FROM standing WHERE round = {} LIMIT 1;",
            py_json(&json!(a.name))
        ))
        .await?;
    if !used.is_empty() {
        return Err(format!("Runde {} gibt es schon in der Datenbank", a.name));
    }
    let known = record::people_by_slug(&store).await?;
    let current = record::current(&store).await?;
    let mut keys: Vec<(String, String)> = vec![];
    if let Some(q) = &a.select {
        for v in store.select(q).await? {
            let k = v
                .as_str()
                .map(record::plain_key)
                .or_else(|| v.get("key").and_then(Value::as_str).map(String::from));
            let Some(k) = k else {
                return Err(format!(
                    "--select muss Personenschlüssel liefern (SELECT VALUE record::id(id) …), bekam {v}"
                ));
            };
            keys.push((k.clone(), String::new()));
        }
    }
    for n in &a.people {
        let name = record::without_title(n);
        keys.push((record::key_for(&name, &known), name));
    }
    let mut seen = BTreeSet::new();
    keys.retain(|(k, _)| seen.insert(k.clone()));
    if keys.is_empty() {
        return Err("keine Personen: --select ABFRAGE oder --people NAME …".into());
    }
    let names = store.select("SELECT record::id(id) AS key, name, identity, identity_uncertain, affiliation FROM person;").await?;
    let names: BTreeMap<String, Value> = names
        .into_iter()
        .map(|p| (p["key"].as_str().unwrap_or_default().to_string(), p))
        .collect();
    let mut base = vec![];
    let mut new_people = 0;
    for (k, name) in &keys {
        let r = match (current.get(k), names.get(k)) {
            (Some(r), _) => r.clone(),
            (None, Some(p)) => normalize(
                &json!({"key": k, "name": p["name"], "identity": p["identity"],
                "identity_uncertain": p["identity_uncertain"], "affiliation": p["affiliation"]}),
            ),
            (None, None) if a.kind == Kind::Research && !name.is_empty() => {
                new_people += 1;
                normalize(&json!({"key": k, "name": name}))
            }
            (None, None) => {
                return Err(format!(
                    "unbekannte Person {}",
                    if name.is_empty() { k } else { name }
                ));
            }
        };
        if a.kind != Kind::Research && r.get("_round").is_none_or(Value::is_null) {
            return Err(format!(
                "{}: noch keine Einordnung; für {} braucht es eine",
                r["name"],
                a.kind.as_str()
            ));
        }
        base.push(r);
    }
    let method_path = a.method.clone().or_else(|| ws.method(a.kind));
    let method = match &method_path {
        Some(p) => std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?,
        None => String::new(),
    };
    let cfg = Config {
        name: a.name.clone(),
        kind: a.kind,
        goal: a.goal.trim().to_string(),
        created: today(),
        date: a.date.clone(),
        rules: a.rules.clone(),
        batch_size: a.batch_size,
        seed: seed_of(&a.name),
        auto_accept: true,
        method: method_path.as_ref().map(|p| ws.show(p)),
    };
    std::fs::create_dir_all(dir.join("batches")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("results")).map_err(|e| e.to_string())?;
    write(&dir.join("round.toml"), &toml::to_string(&cfg).unwrap())?;
    let instructions = format!(
        "# Runde {} ({}): Anleitung\n\n**Ziel:** {}\n\n{}",
        cfg.name,
        cfg.kind.as_str(),
        cfg.goal,
        if method.trim().is_empty() {
            default_method(cfg.kind).to_string()
        } else {
            method
        }
    );
    write(&dir.join("instructions.md"), &instructions)?;
    write_jsonl(&dir.join("base.jsonl"), &base)?;
    let round = Round {
        dir: dir.clone(),
        cfg,
    };
    round.log("new", json!({"people": base.len(), "new_people": new_people, "select": a.select, "rules": a.rules}))?;
    Ok(Report::new(
        format!(
            "Runde {} angelegt: {} Personen ({} neu), {}.\nAnleitung prüfen und anpassen: {}\nWeiter: cargo xtask round batches {}",
            a.name,
            base.len(),
            new_people,
            ws.show(&dir),
            ws.show(&dir.join("instructions.md")),
            a.name
        ),
        json!({"round": a.name, "people": base.len(), "new_people": new_people, "dir": dir, "next": format!("cargo xtask round batches {}", a.name)}),
    ))
}

fn seed_of(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

fn default_method(kind: Kind) -> &'static str {
    match kind {
        Kind::Text => {
            "Nur die Sprache ändert sich, nicht der Inhalt. Keine Websuche, kein eigenes Wissen über die Personen, \
             keine neuen Fakten. Alle Fakten, Zitate, Daten, Quellenhinweise und Werte bleiben wörtlich, außer wo das \
             Ziel oben etwas anderes verlangt.\n"
        }
        Kind::Rescore => {
            "Ordne jede Person nur aus den mitgegebenen Belegen neu ein. Keine Websuche, kein eigenes Wissen über die \
             Personen. Die bisherigen Werte sind entfernt; schätze nicht, wie sie lauteten.\n"
        }
        Kind::Research => {
            "Recherchiere jede Person im Web und ordne sie ein. Nur Belege mit Quelle.\n"
        }
    }
}

// ------------------------------------------------------------------ batches

/// What an agent sees of a (prepared) record.
fn view(kind: Kind, r: &Value, appearances: &[String]) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), r["name"].clone());
    match kind {
        Kind::Text => {
            o.insert("evidence".into(), r["evidence"].clone());
            o.insert("note".into(), r["note"].clone());
        }
        Kind::Rescore => {
            for k in [
                "identity",
                "affiliation",
                "evidence",
                "note",
                "verified",
                "sources",
            ] {
                o.insert(k.into(), r[k].clone());
            }
            let st: Vec<Value> = r["stances"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| {
                    let mut s = s.clone();
                    let hd_item = s["item"].clone();
                    s["axis"] = Value::Null;
                    s["value"] = Value::Null;
                    s["item"] = hd_item;
                    s
                })
                .collect();
            o.insert("stances".into(), Value::Array(st));
        }
        Kind::Research => {
            o.insert("identity".into(), r["identity"].clone());
            o.insert("affiliation".into(), r["affiliation"].clone());
            o.insert("appearances".into(), json!(appearances));
        }
    }
    Value::Object(o)
}

pub async fn batches(ws: &Workspace, name: &str, force: bool) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    if !round.batch_files("results").is_empty() && !force {
        return Err("es gibt schon Ergebnisse; neue Pakete würden nicht mehr passen (--force, wenn gewollt)".into());
    }
    let rules = round.rules()?;
    let base = round.base()?;
    let store = Store::open(ws).await?;
    let mut appearances: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if round.cfg.kind == Kind::Research {
        for a in store
            .select("SELECT record::id(in) AS key, out.podcast.name AS podcast, out.title AS title, out.date AS date FROM appeared_in ORDER BY date;")
            .await?
        {
            let line = format!("{} ({}, {})", a["title"].as_str().unwrap_or(""), a["podcast"].as_str().unwrap_or(""), &a["date"].as_str().unwrap_or("")[..10.min(a["date"].as_str().unwrap_or("").len())]);
            appearances.entry(a["key"].as_str().unwrap_or_default().to_string()).or_default().push(line);
        }
    }
    let mut order: Vec<usize> = (0..base.len()).collect();
    shuffle(&mut order, round.cfg.seed);
    for old in round.batch_files("batches") {
        std::fs::remove_file(old).map_err(|e| e.to_string())?;
    }
    let size = round.cfg.batch_size.max(1);
    let mut n_batches = 0;
    for (i, chunk) in order.chunks(size).enumerate() {
        let rows: Vec<Value> = chunk
            .iter()
            .map(|&k| {
                let (r, _) = rules::apply(&rules, &base[k], true);
                let key = base[k]["key"].as_str().unwrap_or_default();
                view(
                    round.cfg.kind,
                    &r,
                    appearances.get(key).map(Vec::as_slice).unwrap_or(&[]),
                )
            })
            .collect();
        write_jsonl(&round.batch_path(i + 1), &rows)?;
        n_batches += 1;
    }
    round.log("batches", json!({"batches": n_batches, "size": size}))?;
    Ok(Report::new(
        format!(
            "{n_batches} Pakete zu höchstens {size} Personen in {}.\nJe Paket einen Bearbeiter starten mit dem Text aus: cargo xtask round prompt {name} N\nDanach: cargo xtask round check {name}",
            ws.show(&round.path("batches"))
        ),
        json!({"batches": n_batches, "next": format!("cargo xtask round prompt {name} 1")}),
    ))
}

// ------------------------------------------------------------------ prompt

fn result_shape(kind: Kind) -> String {
    let fields = kind.fields();
    let example = match kind {
        Kind::Text => {
            r#"{"name": "…", "evidence": "…", "note": "…", "changes": [...], "unsure": [...]}"#
                .to_string()
        }
        _ => format!(
            "{{\"name\": \"…\", {}, \"changes\": [...], \"unsure\": [...]}}",
            fields
                .iter()
                .map(|f| format!("\"{f}\": …"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let optional = kind.optional();
    let mut s = format!("Jede Zeile ist ein JSON-Objekt:\n\n    {example}\n\n");
    s.push_str(&format!(
        "- Pflichtfelder: `name` (genau wie in der Eingabe), {}.\n",
        fields
            .iter()
            .filter(|f| !optional.contains(f))
            .map(|f| format!("`{f}`"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    if !optional.is_empty() {
        s.push_str(&format!(
            "- {} darfst du weglassen, wenn du die Achse nicht geprüft hast; `null` heißt „geprüft, nicht belegbar“.\n",
            optional.iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(" und ")
        ));
    }
    s.push_str(
        "- `changes`: für jedes Feld, das du gegenüber der Eingabe änderst oder neu setzt, mindestens ein Eintrag \
         `{\"field\": \"…\", \"what\": \"was sich ändert\", \"why\": \"warum\"}`. Eine Änderung ohne Begründung wird \
         nicht übernommen.\n\
         - `unsure`: jede Stelle, an der du unsicher warst oder abwägen musstest, als `{\"field\": \"…\", \"why\": \"…\"}`. \
         Lieber einmal zu viel: diese Stellen sieht sich ein Mensch an. Leer: `[]`.\n",
    );
    s
}

pub fn prompt(ws: &Workspace, name: &str, n: usize) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let batch = round.batch_path(n);
    if !batch.exists() {
        return Err(format!(
            "Paket {n} gibt es nicht (cargo xtask round batches {name})"
        ));
    }
    let total = round.batch_files("batches").len();
    let people = read_jsonl(&batch)?.len();
    let instructions =
        std::fs::read_to_string(round.path("instructions.md")).map_err(|e| e.to_string())?;
    let kind = round.cfg.kind;
    let access = if kind.web() {
        "Websuche ist erlaubt und nötig. Jeder Wert braucht eine Quelle, die du selbst geöffnet hast."
    } else {
        "Keine Websuche, kein eigenes Wissen über die Personen: nur, was in der Eingabe steht."
    };
    let text = format!(
        "Du bearbeitest Paket {n} von {total} der Runde „{name}“ ({kind}), {people} Personen.\n\n\
         **Ziel der Runde:** {goal}\n\n\
         ## Dateien\n\n\
         - Eingabe: `{input}` (JSONL, eine Person je Zeile)\n\
         - Ausgabe: `{output}` (JSONL, eine Zeile je Person, in der Reihenfolge der Eingabe)\n\n\
         Lies nur die Eingabe und schreibe nur die Ausgabe: kein Zugriff auf andere Dateien, das Repository, die \
         Datenbank oder die Website. {access}\n\n\
         Schreibe nach jeder Person ihre Zeile (anhängen). Hat die Ausgabe schon Zeilen, mach mit der ersten Person \
         weiter, die fehlt. Prüfe am Ende mit python3, dass jede Zeile gültiges JSON ist und jede Person der Eingabe \
         genau einmal vorkommt. Melde zum Schluss nur, wie viele Personen du bearbeitet hast; alles Inhaltliche gehört \
         in `changes` und `unsure`, nicht in deine Antwort.\n\n\
         ## Ausgabe\n\n{shape}\n\
         ---\n\n{instructions}",
        kind = kind.as_str(),
        goal = round.cfg.goal,
        input = batch.display(),
        output = round.result_path(n).display(),
        shape = result_shape(kind),
    );
    Ok(Report::new(
        text.clone(),
        json!({"prompt": text, "batch": batch, "result": round.result_path(n)}),
    ))
}

// ------------------------------------------------------------------ check

struct Checked {
    /// key → result record, as the agent wrote it.
    results: BTreeMap<String, Value>,
    errors: Vec<String>,
    /// batch number → (people in batch, lines in result)
    batches: Vec<(usize, usize, usize)>,
}

fn check_results(round: &Round, base: &[Value]) -> Result<Checked, String> {
    let kind = round.cfg.kind;
    let by_name: BTreeMap<String, String> = base
        .iter()
        .map(|r| {
            (
                slug(r["name"].as_str().unwrap_or_default()),
                r["key"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let mut results = BTreeMap::new();
    let mut errors = vec![];
    let mut batches = vec![];
    for (i, b) in round.batch_files("batches").iter().enumerate() {
        let n = i + 1;
        let want: Vec<String> = read_jsonl(b)?
            .iter()
            .map(|r| r["name"].as_str().unwrap_or_default().to_string())
            .collect();
        let rp = round.result_path(n);
        let got = if rp.exists() {
            match read_jsonl(&rp) {
                Ok(g) => g,
                Err(e) => {
                    errors.push(e);
                    batches.push((n, want.len(), 0));
                    continue;
                }
            }
        } else {
            vec![]
        };
        batches.push((n, want.len(), got.len()));
        let mut seen = BTreeSet::new();
        for (j, r) in got.iter().enumerate() {
            let who = r["name"].as_str().unwrap_or("?");
            let at = format!("Paket {n}, Zeile {} ({who})", j + 1);
            if !want.iter().any(|w| w == who) {
                errors.push(format!("{at}: nicht in der Eingabe"));
                continue;
            }
            if !seen.insert(who.to_string()) {
                errors.push(format!("{at}: doppelt"));
                continue;
            }
            for f in kind.fields() {
                if !kind.optional().contains(f) && r.get(*f).is_none() {
                    errors.push(format!("{at}: Feld {f} fehlt"));
                }
            }
            for f in ["changes", "unsure"] {
                match r.get(f) {
                    Some(Value::Array(a)) => {
                        for c in a {
                            if c.get("field").and_then(Value::as_str).is_none()
                                || c.get("why").and_then(Value::as_str).is_none()
                            {
                                errors.push(format!("{at}: {f} braucht je Eintrag field und why"));
                                break;
                            }
                        }
                    }
                    _ => errors.push(format!("{at}: {f} fehlt (Liste, auch leer)")),
                }
            }
            if let Some(k) = by_name.get(&slug(who)) {
                results.insert(k.clone(), r.clone());
            }
        }
        if rp.exists() {
            for w in &want {
                if !seen.contains(w) {
                    errors.push(format!("Paket {n}: {w} fehlt"));
                }
            }
        }
    }
    Ok(Checked {
        results,
        errors,
        batches,
    })
}

pub fn check(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let base = round.base()?;
    let c = check_results(&round, &base)?;
    let done = c
        .batches
        .iter()
        .filter(|(_, want, got)| got >= want && *want > 0)
        .count();
    let missing: Vec<usize> = c
        .batches
        .iter()
        .filter(|(_, w, g)| g < w)
        .map(|(n, _, _)| *n)
        .collect();
    let mut text = format!(
        "{done} von {} Paketen vollständig, {} von {} Personen.",
        c.batches.len(),
        c.results.len(),
        base.len()
    );
    if !missing.is_empty() {
        text.push_str(&format!(
            "\nOffen: Paket {}",
            missing
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for e in c.errors.iter().take(60) {
        text.push_str(&format!("\n  X {e}"));
    }
    if c.errors.is_empty() && missing.is_empty() {
        text.push_str(&format!("\nWeiter: cargo xtask round review {name}"));
    }
    Ok(Report::new(
        text,
        json!({"complete": done, "batches": c.batches.len(), "people": c.results.len(), "missing": missing, "errors": c.errors}),
    ))
}

// ------------------------------------------------------------------ review

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: String,
    pub key: String,
    pub name: String,
    pub field: String,
    pub before: Value,
    pub after: Value,
    /// What the agent said about this field.
    pub what: Vec<String>,
    pub why: Vec<String>,
    pub unsure: Vec<String>,
    /// Why this item needs a decision; empty = accepted with the agent's reason.
    pub flags: Vec<String>,
}

/// The base record after the round's stored rules (what agents started from), and the rule changes.
fn prepared(round: &Round, base: &Value) -> Result<(Value, Vec<(String, &'static str)>), String> {
    let rules = round.rules()?;
    Ok(rules::apply(&rules, base, false))
}

/// The agent's record merged onto the prepared base: only the kind's fields change.
fn merged(kind: Kind, prep: &Value, result: &Value) -> Value {
    let mut out = prep.clone();
    for f in kind.fields() {
        if let Some(v) = result.get(*f) {
            out[*f] = v.clone();
        }
    }
    normalize_keep(&out)
}

fn normalize_keep(r: &Value) -> Value {
    let mut n = normalize(r);
    for k in ["_round", "_assessed_at"] {
        if let Some(v) = r.get(k) {
            n[k] = v.clone();
        }
    }
    n
}

fn flags(field: &str, before: &Value, after: &Value) -> Vec<String> {
    let mut f = vec![];
    match (before, after) {
        (Value::String(b), Value::String(a)) if field == "evidence" || field == "note" => {
            let codes = rules::codes(a);
            if !codes.is_empty() {
                f.push(format!("Kürzel übrig: {}", codes.join(", ")));
            }
            let lost = rules::lost_numbers(b, a);
            if !lost.is_empty() {
                f.push(format!("Zahlen fehlen: {}", lost.join(", ")));
            }
            if b.len() > 80 && a.len() * 10 < b.len() * 6 {
                f.push(format!("um {} % kürzer", 100 - 100 * a.len() / b.len()));
            }
        }
        _ if AXES.contains(&field) => match (before.as_f64(), after.as_f64()) {
            (Some(_), None) => f.push("Wert entfällt".into()),
            (None, Some(_)) => {}
            (Some(b), Some(a)) => {
                if (a - b).abs() >= 0.5 {
                    f.push(format!("Änderung um {:.1}", a - b));
                }
                if a * b < 0.0 {
                    f.push("Vorzeichenwechsel".into());
                }
            }
            _ => {}
        },
        _ if field == "sources" => {
            let a: BTreeSet<&str> = after
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let gone = before
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|s| !a.contains(s))
                .count();
            if gone > 0 {
                f.push(format!("{gone} Quelle(n) entfallen"));
            }
        }
        _ if field == "identity" && !before.is_null() => f.push("Identität geändert".into()),
        _ => {}
    }
    f
}

struct Review {
    items: Vec<Item>,
    /// (key, field, rule) for every rule change.
    rule_changes: Vec<(String, String, &'static str)>,
    /// key → final record before decisions (prepared base with agent's fields).
    records: BTreeMap<String, (Value, Value, Value)>,
    check_errors: Vec<String>,
    missing: usize,
}

fn review_data(round: &Round) -> Result<Review, String> {
    let base = round.base()?;
    let c = check_results(round, &base)?;
    let kind = round.cfg.kind;
    let mut items = vec![];
    let mut rule_changes = vec![];
    let mut records = BTreeMap::new();
    let mut missing = 0;
    for b in &base {
        let key = b["key"].as_str().unwrap_or_default().to_string();
        let name = b["name"].as_str().unwrap_or_default().to_string();
        let (prep, changed) = prepared(round, b)?;
        rule_changes.extend(changed.into_iter().map(|(f, r)| (key.clone(), f, r)));
        let Some(res) = c.results.get(&key) else {
            missing += 1;
            continue;
        };
        let m = merged(kind, &prep, res);
        let notes = |list: &str, field: &str, part: &str| -> Vec<String> {
            res[list]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["field"].as_str() == Some(field))
                .filter_map(|c| c[part].as_str().map(String::from))
                .collect()
        };
        for f in kind.fields() {
            let (before, after) = (&prep[*f], &m[*f]);
            let unsure = notes("unsure", f, "why");
            if before == after && unsure.is_empty() {
                continue;
            }
            let why = notes("changes", f, "why");
            let mut fl = if before == after {
                vec![]
            } else {
                flags(f, before, after)
            };
            if before != after && why.is_empty() {
                fl.push("Änderung ohne Begründung".into());
            }
            if !unsure.is_empty() {
                fl.push("Bearbeiter unsicher".into());
            }
            if let Some(errs) = Some(record::validate(&strip_private(&m))).filter(|e| !e.is_empty())
                && f == &kind.fields()[0]
            {
                fl.push(format!("Datensatz ungültig: {}", errs.join("; ")));
            }
            items.push(Item {
                id: format!("{key}.{f}"),
                key: key.clone(),
                name: name.clone(),
                field: f.to_string(),
                before: before.clone(),
                after: after.clone(),
                what: notes("changes", f, "what"),
                why,
                unsure,
                flags: fl,
            });
        }
        // An invalid record must surface even if its first field did not change.
        let errs = record::validate(&strip_private(&m));
        if !errs.is_empty()
            && !items.iter().any(|i| {
                i.key == key && i.flags.iter().any(|f| f.starts_with("Datensatz ungültig"))
            })
        {
            items.push(Item {
                id: format!("{key}.record"),
                key: key.clone(),
                name: name.clone(),
                field: "record".into(),
                before: Value::Null,
                after: Value::Null,
                what: vec![],
                why: vec![],
                unsure: vec![],
                flags: vec![format!("Datensatz ungültig: {}", errs.join("; "))],
            });
        }
        records.insert(key, (b.clone(), prep, m));
    }
    Ok(Review {
        items,
        rule_changes,
        records,
        check_errors: c.errors,
        missing,
    })
}

fn strip_private(r: &Value) -> Value {
    let mut r = r.clone();
    if let Some(o) = r.as_object_mut() {
        o.retain(|k, _| !k.starts_with('_'));
    }
    r
}

fn latest_decisions(round: &Round) -> Result<BTreeMap<String, Value>, String> {
    Ok(round
        .decisions()?
        .into_iter()
        .map(|d| (d["item"].as_str().unwrap_or_default().to_string(), d))
        .collect())
}

fn show_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "–".into(),
        v => py_json(v),
    }
}

pub fn review(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let r = review_data(&round)?;
    if r.missing > 0 || !r.check_errors.is_empty() {
        return Err(format!(
            "Ergebnisse unvollständig ({} Personen fehlen, {} Fehler): cargo xtask round check {name}",
            r.missing,
            r.check_errors.len()
        ));
    }
    let decided = latest_decisions(&round)?;
    let flagged: Vec<&Item> = r
        .items
        .iter()
        .filter(|i| !i.flags.is_empty() || !round.cfg.auto_accept)
        .collect();
    let pending: Vec<&&Item> = flagged
        .iter()
        .filter(|i| !decided.contains_key(&i.id))
        .collect();
    let mut md = format!(
        "# Durchsicht Runde {name}\n\n{} Änderungen, davon {} mit Markierung ({} noch offen). {} Änderungen durch Regeln ({}).\n\n\
         Ohne Markierung wird die Änderung mit der Begründung des Bearbeiters übernommen. Entscheiden:\n\n    \
         cargo xtask round decide {name} ID --accept|--reject|--edit WERT --reason \"…\"\n\n",
        r.items.len(),
        flagged.len(),
        pending.len(),
        r.rule_changes.len(),
        round.cfg.rules.join(", "),
    );
    for i in &flagged {
        let state = match decided.get(&i.id) {
            Some(d) => format!(
                "entschieden: {} ({}: {})",
                d["action"].as_str().unwrap_or(""),
                d["by"].as_str().unwrap_or(""),
                d["reason"].as_str().unwrap_or("")
            ),
            None => "**offen**".into(),
        };
        md.push_str(&format!(
            "## `{}` · {} · {}\n\n- Markierung: {}\n- Stand: {state}\n",
            i.id,
            i.name,
            i.field,
            i.flags.join("; ")
        ));
        for (label, list) in [
            ("Änderung", &i.what),
            ("Begründung", &i.why),
            ("Unsicher", &i.unsure),
        ] {
            for x in list {
                md.push_str(&format!("- {label}: {x}\n"));
            }
        }
        if i.field != "record" && i.before != i.after {
            let diff = match (&i.before, &i.after) {
                (Value::String(a), Value::String(b)) => rules::word_diff(a, b),
                (a, b) => format!("{} → {}", show_value(a), show_value(b)),
            };
            md.push_str(&format!("\n> {diff}\n"));
        }
        md.push('\n');
    }
    let path = round.path("review.md");
    write(&path, &md)?;
    let mut text = format!(
        "{} Änderungen: {} ohne Markierung (werden mit der Begründung übernommen), {} markiert, davon {} offen.\nDurchsicht: {}",
        r.items.len(),
        r.items.len() - flagged.len(),
        flagged.len(),
        pending.len(),
        ws.show(&path)
    );
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for i in &flagged {
        for f in &i.flags {
            let head = f.split(':').next().unwrap_or(f).to_string();
            *counts.entry(head).or_default() += 1;
        }
    }
    for (f, n) in &counts {
        text.push_str(&format!("\n  {n:>4} × {f}"));
    }
    text.push_str(&if pending.is_empty() {
        format!("\nWeiter: cargo xtask round build {name}")
    } else {
        format!("\nWeiter: cargo xtask round decide {name} ID … (Liste: cargo xtask round pending {name})")
    });
    Ok(Report::new(
        text,
        json!({"items": r.items.len(), "flagged": flagged.len(), "pending": pending.iter().map(|i| &i.id).collect::<Vec<_>>(), "flags": counts, "file": path}),
    ))
}

pub fn pending(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let r = review_data(&round)?;
    let decided = latest_decisions(&round)?;
    let open: Vec<&Item> = r
        .items
        .iter()
        .filter(|i| (!i.flags.is_empty() || !round.cfg.auto_accept) && !decided.contains_key(&i.id))
        .collect();
    let text = if open.is_empty() {
        "Nichts offen.".to_string()
    } else {
        open.iter()
            .map(|i| format!("{}  [{}]", i.id, i.flags.join("; ")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    Ok(Report::new(text, json!({"pending": open})))
}

// ------------------------------------------------------------------ decide

pub enum Action {
    Accept,
    Reject,
    Edit(Value),
}

pub fn decide(
    ws: &Workspace,
    name: &str,
    ids: &[String],
    action: Action,
    reason: &str,
    by: &str,
) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    if reason.trim().len() < 3 {
        return Err("--reason: jede Entscheidung braucht eine Begründung".into());
    }
    if !["human", "agent"].contains(&by) {
        return Err("--by: human oder agent".into());
    }
    let r = review_data(&round)?;
    let known: BTreeMap<&str, &Item> = r.items.iter().map(|i| (i.id.as_str(), i)).collect();
    let ids: Vec<String> = if ids.len() == 1 && ids[0] == "all-pending" {
        let decided = latest_decisions(&round)?;
        r.items
            .iter()
            .filter(|i| !i.flags.is_empty() && !decided.contains_key(&i.id))
            .map(|i| i.id.clone())
            .collect()
    } else {
        ids.to_vec()
    };
    for id in &ids {
        if !known.contains_key(id.as_str()) {
            return Err(format!(
                "{id}: keine Änderung dieser Runde (cargo xtask round pending {name})"
            ));
        }
    }
    let (act, value) = match &action {
        Action::Accept => ("accept", Value::Null),
        Action::Reject => ("reject", Value::Null),
        Action::Edit(v) => ("edit", v.clone()),
    };
    if matches!(action, Action::Edit(_)) && ids.len() != 1 {
        return Err("--edit gilt für genau eine Änderung".into());
    }
    for id in &ids {
        let mut d =
            json!({"item": id, "action": act, "reason": reason.trim(), "by": by, "at": now()});
        if act == "edit" {
            d["value"] = value.clone();
        }
        append_jsonl(&round.path("decisions.jsonl"), &d)?;
    }
    round.log("decide", json!({"items": ids, "action": act}))?;
    Ok(Report::new(
        format!("{} Entscheidung(en) festgehalten: {act}.", ids.len()),
        json!({"decided": ids}),
    ))
}

// ------------------------------------------------------------------ build

struct Built {
    records: Vec<Value>,
    /// Decision rows for the database, without round/ids (added at apply).
    decisions: Vec<Value>,
    changed: usize,
    unchanged: usize,
    errors: Vec<String>,
}

fn build_data(round: &Round) -> Result<Built, String> {
    let r = review_data(round)?;
    if r.missing > 0 || !r.check_errors.is_empty() {
        return Err(format!(
            "Ergebnisse unvollständig: cargo xtask round check {}",
            round.cfg.name
        ));
    }
    let decided = latest_decisions(round)?;
    let mut errors = vec![];
    let mut decisions = vec![];
    let mut finals: BTreeMap<String, Value> = r
        .records
        .iter()
        .map(|(k, (_, prep, _))| (k.clone(), prep.clone()))
        .collect();
    for (key, field, rule) in &r.rule_changes {
        let about = rules::find(rule).map(|x| x.about).unwrap_or("");
        decisions.push(json!({"person": key, "field": field, "action": "accept", "by": "rule", "reason": format!("Regel {rule}: {about}"), "flags": []}));
    }
    for i in &r.items {
        if i.field == "record" {
            errors.push(format!("{}: {}", i.id, i.flags.join("; ")));
            continue;
        }
        let needs = !i.flags.is_empty() || !round.cfg.auto_accept;
        let d = decided.get(&i.id);
        if needs && d.is_none() {
            errors.push(format!(
                "{}: nicht entschieden ({})",
                i.id,
                i.flags.join("; ")
            ));
            continue;
        }
        let rec = finals.get_mut(&i.key).unwrap();
        let (action, by, reason) = match d {
            Some(d) => (
                d["action"].as_str().unwrap_or("").to_string(),
                d["by"].as_str().unwrap_or("").to_string(),
                d["reason"].as_str().unwrap_or("").to_string(),
            ),
            None if i.before == i.after => continue,
            None => ("accept".into(), "agent".into(), i.why.join(" ")),
        };
        match action.as_str() {
            "accept" => rec[&i.field] = i.after.clone(),
            "edit" => rec[&i.field] = d.map(|d| d["value"].clone()).unwrap_or(Value::Null),
            _ => {}
        }
        let mut row = json!({"person": i.key, "field": i.field, "action": action, "by": by, "reason": reason, "flags": i.flags});
        if by != "agent" && !i.why.is_empty() {
            row["agent_reason"] = json!(i.why.join(" "));
        }
        decisions.push(row);
    }
    let mut records = vec![];
    let (mut changed, mut unchanged) = (0, 0);
    for (key, (base, _, _)) in &r.records {
        let f = normalize_keep(&finals[key]);
        let errs = record::validate(&strip_private(&f));
        if !errs.is_empty() {
            errors.push(format!(
                "{key}: nach den Entscheidungen ungültig: {}",
                errs.join("; ")
            ));
        }
        if record::same(base, &f) && round.cfg.kind == Kind::Text {
            unchanged += 1;
            continue;
        }
        changed += 1;
        records.push(f);
    }
    Ok(Built {
        records,
        decisions,
        changed,
        unchanged,
        errors,
    })
}

pub fn build(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let b = build_data(&round)?;
    if !b.errors.is_empty() {
        let mut text = format!("{} Fehler, nichts geschrieben:", b.errors.len());
        for e in b.errors.iter().take(60) {
            text.push_str(&format!("\n  X {e}"));
        }
        return Err(text);
    }
    let rows: Vec<Value> = b.records.iter().map(strip_private).collect();
    write_jsonl(&round.path("build.jsonl"), &rows)?;
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for d in &b.decisions {
        *by.entry(format!(
            "{} {}",
            d["by"].as_str().unwrap_or(""),
            d["action"].as_str().unwrap_or("")
        ))
        .or_default() += 1;
    }
    round.log(
        "build",
        json!({"records": b.changed, "unchanged": b.unchanged, "decisions": by}),
    )?;
    let summary: Vec<String> = by.iter().map(|(k, n)| format!("{k} {n}")).collect();
    Ok(Report::new(
        format!(
            "{} neue Einordnungen, {} unverändert übergangen. Entscheidungen: {}.\n{}\nWeiter: cargo xtask round apply {name}",
            b.changed,
            b.unchanged,
            summary.join(", "),
            ws.show(&round.path("build.jsonl"))
        ),
        json!({"records": b.changed, "unchanged": b.unchanged, "decisions": by, "next": format!("cargo xtask round apply {name}")}),
    ))
}

// ------------------------------------------------------------------ apply

pub async fn apply(ws: &Workspace, name: &str, dry_run: bool) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let b = build_data(&round)?;
    if !b.errors.is_empty() {
        return Err(format!(
            "{} Fehler: cargo xtask round build {name}",
            b.errors.len()
        ));
    }
    let store = Store::open(ws).await?;
    if !store
        .select(&format!("SELECT VALUE id FROM round:`{name}`;"))
        .await?
        .is_empty()
        || !store
            .select(&format!(
                "SELECT VALUE id FROM standing WHERE round = '{name}' LIMIT 1;"
            ))
            .await?
            .is_empty()
    {
        return Err(format!("Runde {name} ist schon eingespielt"));
    }
    let current = record::current(&store).await?;
    let known = record::people_by_slug(&store).await?;
    let base: BTreeMap<String, Value> = round
        .base()?
        .into_iter()
        .map(|r| (r["key"].as_str().unwrap_or_default().to_string(), r))
        .collect();
    let date = round.cfg.date.clone().unwrap_or_else(now);
    let at = timestamp(&date)?;
    let mut stmts = vec![];
    let mut errors = vec![];
    let mut new_people = 0;
    for r in &b.records {
        let key = r["key"].as_str().unwrap_or_default();
        let was = &base[key];
        match (current.get(key), was.get("_round").filter(|v| !v.is_null())) {
            (Some(now), Some(_)) if !record::same(now, was) || now["_round"] != was["_round"] => {
                errors.push(format!("{key}: die Einordnung hat sich seit Beginn der Runde geändert ({}); Runde neu aufsetzen", now["_round"]))
            }
            (Some(now), None) => errors.push(format!("{key}: hat inzwischen eine Einordnung ({})", now["_round"])),
            (Some(now), _) if now["_assessed_at"].as_str().is_some_and(|t| t >= at.as_str()) => {
                errors.push(format!("{key}: Datum {date} liegt nicht nach der bisherigen Einordnung"))
            }
            _ => {}
        }
        let is_new = !known.values().any(|k| k == key);
        new_people += is_new as usize;
        stmts.extend(record::statements(key, name, &at, r, is_new));
    }
    if !errors.is_empty() {
        return Err(format!(
            "{} Konflikte, nichts eingespielt:\n  X {}",
            errors.len(),
            errors.join("\n  X ")
        ));
    }
    let mut rr = Map::new();
    rr.insert("id".into(), json!(format!("round:{name}")));
    rr.insert("kind".into(), json!(round.cfg.kind.as_str()));
    rr.insert("goal".into(), json!(round.cfg.goal));
    rr.insert("method".into(), json!(ws.show(&round.dir)));
    rr.insert("applied_at".into(), json!(at));
    rr.insert("people".into(), json!(b.records.len()));
    stmts.insert(0, create("round", &rr));
    let mut counters: BTreeMap<String, usize> = BTreeMap::new();
    for d in &b.decisions {
        let key = d["person"].as_str().unwrap_or_default();
        let field = d["field"].as_str().unwrap_or_default();
        let base_id = format!("{name}__{key}__{field}");
        let n = counters.entry(base_id.clone()).or_default();
        *n += 1;
        let mut row = d.as_object().unwrap().clone();
        row.insert("id".into(), json!(format!("decision:{base_id}__{n}")));
        row.insert("round".into(), json!(format!("round:{name}")));
        row.insert("person".into(), json!(format!("person:{key}")));
        row.insert("decided_at".into(), json!(at));
        stmts.push(create("decision", &row));
    }
    let n_decisions = b.decisions.len();
    if dry_run {
        return Ok(Report::new(
            format!(
                "Probelauf: {} Einordnungen ({} neue Personen), {n_decisions} Entscheidungen. Nichts geschrieben.",
                b.records.len(),
                new_people
            ),
            json!({"records": b.records.len(), "new_people": new_people, "decisions": n_decisions, "dry_run": true}),
        ));
    }
    store.transaction(&stmts).await?;
    let (version, _) = store.export(ws).await?;
    let readme = readme(&round, &b, &date)?;
    write(&round.path("README.md"), &readme)?;
    round.log(
        "apply",
        json!({"records": b.records.len(), "decisions": n_decisions, "version": version}),
    )?;
    Ok(Report::new(
        format!(
            "Runde {name} eingespielt: {} Einordnungen, {n_decisions} Entscheidungen. Export Version {version}.\nWeiter: cargo xtask publish",
            b.records.len()
        ),
        json!({"records": b.records.len(), "decisions": n_decisions, "version": version, "next": "cargo xtask publish"}),
    ))
}

fn readme(round: &Round, b: &Built, date: &str) -> Result<String, String> {
    let c = &round.cfg;
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for d in &b.decisions {
        *by.entry(format!(
            "{} · {}",
            d["by"].as_str().unwrap_or(""),
            d["action"].as_str().unwrap_or("")
        ))
        .or_default() += 1;
    }
    let explicit: Vec<&Value> = b
        .decisions
        .iter()
        .filter(|d| d["by"] == "human" || d["flags"].as_array().is_some_and(|f| !f.is_empty()))
        .collect();
    let mut s = format!(
        "# Runde {} ({})\n\n**Ziel:** {}\n\n- Angelegt {}, eingespielt mit Datum {date}\n- Personen: {} neue Einordnungen, {} unverändert\n- Regeln: {}\n- Anleitung: `instructions.md`{}\n\n## Entscheidungen\n\n",
        c.name,
        c.kind.as_str(),
        c.goal,
        c.created,
        b.changed,
        b.unchanged,
        if c.rules.is_empty() {
            "keine".into()
        } else {
            c.rules.join(", ")
        },
        c.method
            .as_ref()
            .map(|m| format!(" (aus `{m}`)"))
            .unwrap_or_default(),
    );
    for (k, n) in &by {
        s.push_str(&format!("- {k}: {n}\n"));
    }
    if !explicit.is_empty() {
        s.push_str("\n### Markierte Änderungen\n\n");
        for d in explicit {
            s.push_str(&format!(
                "- `{}.{}` {} ({}): {} [{}]\n",
                d["person"].as_str().unwrap_or(""),
                d["field"].as_str().unwrap_or(""),
                d["action"].as_str().unwrap_or(""),
                d["by"].as_str().unwrap_or(""),
                d["reason"].as_str().unwrap_or(""),
                d["flags"]
                    .as_array()
                    .map(|f| f
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("; "))
                    .unwrap_or_default()
            ));
        }
    }
    s.push_str("\nAlle Schritte mit Zeit: `log.jsonl`. Die Entscheidungen stehen auch in der Datenbank (Tabelle `decision`).\n");
    Ok(s)
}

// ------------------------------------------------------------------ status

#[derive(Serialize)]
pub struct State {
    pub name: String,
    pub kind: &'static str,
    pub goal: String,
    pub step: String,
    pub next: String,
}

pub async fn state(
    ws: &Workspace,
    round: &Round,
    applied: &BTreeSet<String>,
) -> Result<State, String> {
    let name = &round.cfg.name;
    let (step, next) = if applied.contains(name) {
        ("eingespielt".to_string(), "cargo xtask publish".to_string())
    } else if round.batch_files("batches").is_empty() {
        (
            "angelegt".into(),
            format!("cargo xtask round batches {name}"),
        )
    } else {
        let base = round.base()?;
        let c = check_results(round, &base)?;
        let open: Vec<usize> = c
            .batches
            .iter()
            .filter(|(_, w, g)| g < w)
            .map(|(n, _, _)| *n)
            .collect();
        if !open.is_empty() {
            (
                format!(
                    "Bearbeitung: {} von {} Paketen offen",
                    open.len(),
                    c.batches.len()
                ),
                format!("cargo xtask round prompt {name} {}", open[0]),
            )
        } else if !c.errors.is_empty() {
            (
                format!("Ergebnisse fehlerhaft ({})", c.errors.len()),
                format!("cargo xtask round check {name}"),
            )
        } else {
            let r = review_data(round)?;
            let decided = latest_decisions(round)?;
            let pending = r
                .items
                .iter()
                .filter(|i| {
                    (!i.flags.is_empty() || !round.cfg.auto_accept) && !decided.contains_key(&i.id)
                })
                .count();
            if pending > 0 {
                (
                    format!("Durchsicht: {pending} offen"),
                    format!("cargo xtask round review {name}"),
                )
            } else if !round.path("build.jsonl").exists() {
                (
                    "entschieden".into(),
                    format!("cargo xtask round build {name}"),
                )
            } else {
                ("gebaut".into(), format!("cargo xtask round apply {name}"))
            }
        }
    };
    let _ = ws;
    Ok(State {
        name: name.clone(),
        kind: round.cfg.kind.as_str(),
        goal: round.cfg.goal.clone(),
        step,
        next,
    })
}

pub fn all(ws: &Workspace) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(ws.rounds())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("round.toml").exists())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}
