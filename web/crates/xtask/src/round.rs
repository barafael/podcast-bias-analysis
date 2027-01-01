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
            // No note: the agent does not see it (it holds the history), so it stays as it was.
            Kind::Rescore => &[
                "ki",
                "la",
                "hd",
                "ip",
                "ur",
                "confidence",
                "evidence",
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
    /// `round check` warns about results with fewer sources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_sources: Option<usize>,
    /// Only these of the kind's fields may change (empty: all of them).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
}

fn yes() -> bool {
    true
}

pub struct Round {
    pub dir: PathBuf,
    pub cfg: Config,
}

impl Round {
    /// The fields this round may change: the kind's, or the subset named at `round new --fields`.
    pub fn fields(&self) -> Vec<&'static str> {
        let all = self.cfg.kind.fields();
        if self.cfg.fields.is_empty() {
            all.to_vec()
        } else {
            let mut f: Vec<&str> = all
                .iter()
                .copied()
                .filter(|f| self.cfg.fields.iter().any(|g| g == f))
                .collect();
            if self.adds_sources() {
                f.push("sources");
            }
            f
        }
    }

    /// A research round limited to some fields still needs sources for them: they are added to the
    /// record's sources, never replace them (the stances refer to the old ones).
    pub fn adds_sources(&self) -> bool {
        self.cfg.kind == Kind::Research
            && !self.cfg.fields.is_empty()
            && !self.cfg.fields.iter().any(|f| f == "sources")
    }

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

    fn dropped(&self) -> Option<Value> {
        serde_json::from_str(&std::fs::read_to_string(self.path("dropped.json")).ok()?).ok()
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
    pub extra: Option<PathBuf>,
    pub fields: Vec<String>,
    pub min_sources: Option<usize>,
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
    if let Some(f) = a
        .fields
        .iter()
        .find(|f| !a.kind.fields().contains(&f.as_str()))
    {
        return Err(format!(
            "--fields: {f} gibt es in einer {}-Runde nicht; möglich: {}",
            a.kind.as_str(),
            a.kind.fields().join(", ")
        ));
    }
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
        fields: a.fields.clone(),
        min_sources: a.min_sources,
    };
    std::fs::create_dir_all(dir.join("batches")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("results")).map_err(|e| e.to_string())?;
    write(&dir.join("round.toml"), &toml::to_string(&cfg).unwrap())?;
    let extra = match &a.extra {
        Some(p) => {
            std::fs::read_to_string(p)
                .map_err(|e| format!("{}: {e}", p.display()))?
                .trim()
                .to_string()
                + "\n\n"
        }
        None => String::new(),
    };
    let instructions = format!(
        "# Runde {} ({}): Anleitung\n\n**Ziel:** {}\n\n{extra}{}",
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

/// FNV-1a of the name, kept below 2^63 because TOML integers are signed.
fn seed_of(name: &str) -> u64 {
    0x7fff_ffff_ffff_ffff
        & name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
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
            "Ordne jede Person nur aus den mitgegebenen Positionen (mit Datum und Quelle) neu ein. Keine Websuche, \
             kein eigenes Wissen über die Personen. Bisherige Werte und Begründungen sind entfernt; schätze nicht, wie \
             sie lauteten. Schreibe `evidence` neu aus den Positionen; `note` gibst du nicht zurück.\n"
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
        // Blind: evidence and note name the old values („bisher +1,5“, „links vom Grünen-Wert“),
        // so the agent sees only the facts: who, and the positions with their sources.
        Kind::Rescore => {
            for k in ["identity", "affiliation", "verified", "sources"] {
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
            // Only the addresses: what they say and what was concluded stays hidden.
            if let Some(src) = r["sources"].as_array().filter(|a| !a.is_empty()) {
                o.insert("known_sources".into(), Value::Array(src.clone()));
            }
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
            .select("SELECT record::id(in) AS key, out.podcast.name AS podcast, out.title AS title, out.date AS date, out.description AS description FROM appeared_in ORDER BY date;")
            .await?
        {
            let date = a["date"].as_str().unwrap_or("");
            // The start of the description names job and background: what tells namesakes apart.
            let about: String = a["description"].as_str().unwrap_or("").chars().take(400).collect();
            let line = format!(
                "{} ({}, {}){}",
                a["title"].as_str().unwrap_or(""),
                a["podcast"].as_str().unwrap_or(""),
                &date[..10.min(date.len())],
                if about.is_empty() { String::new() } else { format!(": {about} …") }
            );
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

fn result_shape(kind: Kind, fields: &[&str], limited: bool, adds_sources: bool) -> String {
    let example = match kind {
        Kind::Text if !limited => {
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
    let optional: Vec<&str> = kind
        .optional()
        .iter()
        .copied()
        .filter(|f| fields.contains(f))
        .collect();
    let mut s = format!("Jede Zeile ist ein JSON-Objekt:\n\n    {example}\n\n");
    if limited {
        s.push_str(&format!(
            "- **Diese Runde ändert nur {}.** Gib keine anderen Felder zurück, auch wenn dir dort etwas auffällt; \
             schreib es dann in `unsure`.\n",
            fields.iter().filter(|f| **f != "sources" || !adds_sources).map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", ")
        ));
        if adds_sources {
            s.push_str(
                "- `sources`: die Quellen für deine Änderungen (Liste von URLs). Sie werden zu den bisherigen \
                 ergänzt; keine entfällt.\n",
            );
        }
    }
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
         - `unsure`: jede Stelle, an der du unsicher warst oder abwägen musstest, als \
         `{\"field\": \"…\", \"level\": \"…\", \"why\": \"…\"}`. `level`: `rounding`, wenn du zwischen Werten abgewogen hast, \
         die beide belegt sind (z. B. −1,0 oder −1,5); `evidence`, wenn ein Beleg fehlt, schwach oder nur aus einer \
         parteiischen Quelle ist, oder eine Seite sich nicht öffnen ließ. `evidence`-Stellen sieht sich ein Mensch an, \
         `rounding`-Stellen stehen bei der Begründung. Lieber einmal zu viel. Leer: `[]`.\n",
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
        "Websuche ist erlaubt und nötig. Jeder Wert braucht eine Quelle, die du selbst geöffnet hast. \
         `known_sources` in der Eingabe sind Quellen einer früheren Recherche (nur die Adressen): öffne sie, wo sie \
         helfen, übernimm in `sources`, was noch trägt, und ergänze eigene. Lässt du eine weg, nenne in `changes` \
         (field `sources`) den Grund, z. B. nicht mehr erreichbar oder überholt."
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
         Schreibe nach jeder Person ihre Zeile (anhängen). Musst du eine Person abbrechen (Nutzungslimit, Quellen \
         nicht erreichbar, zu wenig Zeit), schreib ihre Zeile trotzdem, mit `\"complete\": false` und einem Eintrag \
         in `unsure` mit `\"field\": \"*\"`, der sagt, was fehlt. Hat die Ausgabe schon Zeilen, arbeite zuerst die \
         Zeilen mit `\"complete\": false` fertig (ersetze sie, ohne das Feld), dann mach mit der ersten Person weiter, \
         die fehlt.{min} Prüfe am Ende mit python3, dass jede Zeile gültiges JSON ist und jede Person der Eingabe \
         genau einmal vorkommt. Melde zum Schluss nur, wie viele Personen du bearbeitet hast; alles Inhaltliche gehört \
         in `changes` und `unsure`, nicht in deine Antwort.\n\n\
         ## Ausgabe\n\n{shape}\n\
         ---\n\n{instructions}",
        kind = kind.as_str(),
        min = round
            .cfg
            .min_sources
            .map(|m| format!(
                " Jede Person braucht mindestens {m} Quellen, die du selbst geöffnet hast."
            ))
            .unwrap_or_default(),
        goal = round.cfg.goal,
        input = batch.display(),
        output = round.result_path(n).display(),
        shape = result_shape(
            kind,
            &round.fields(),
            !round.cfg.fields.is_empty(),
            round.adds_sources()
        ),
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
    /// batch number → (people in batch, finished lines in result)
    batches: Vec<(usize, usize, usize)>,
    /// Lines the agent marked `complete: false`: still open, redone when the agent resumes.
    incomplete: Vec<String>,
    /// Worth a look, but no error (e.g. fewer sources than the round asks for).
    warnings: Vec<String>,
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
    let mut incomplete = vec![];
    let mut warnings = vec![];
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
        let mut finished = 0;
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
            if r.get("complete") == Some(&Value::Bool(false)) {
                let why: Vec<&str> = r["unsure"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|u| u["field"].as_str() == Some("*"))
                    .filter_map(|u| u["why"].as_str())
                    .collect();
                incomplete.push(format!(
                    "Paket {n}: {who} unvollständig{}",
                    if why.is_empty() {
                        String::new()
                    } else {
                        format!(": {}", why.join(" "))
                    }
                ));
                continue;
            }
            finished += 1;
            if let Some(min) = round.cfg.min_sources {
                let got = r["sources"].as_array().map_or(0, Vec::len);
                if got < min {
                    warnings.push(format!("{at}: {got} Quellen, verlangt sind {min}"));
                }
            }
            let fields = round.fields();
            for f in &fields {
                let optional =
                    kind.optional().contains(f) || (*f == "sources" && round.adds_sources());
                if !optional && r.get(*f).is_none() {
                    errors.push(format!("{at}: Feld {f} fehlt"));
                }
            }
            for f in kind.fields() {
                if !fields.contains(f) && r.get(*f).is_some() {
                    errors.push(format!(
                        "{at}: Feld {f} gehört nicht zu dieser Runde (nur {}); weglassen",
                        fields.join(", ")
                    ));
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
            // Form of the stances, so a broken record shows up here and not only in the review.
            if let Some(Value::Array(st)) = r.get("stances") {
                for (i, x) in st.iter().enumerate() {
                    if !x["axis"].is_null() && x["value"].is_null() {
                        errors.push(format!(
                            "{at}: Position {}: axis={} ohne value (ohne Wert: axis null setzen)",
                            i + 1,
                            x["axis"].as_str().unwrap_or("?")
                        ));
                    }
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
        batches.push((n, want.len(), finished));
    }
    Ok(Checked {
        results,
        errors,
        incomplete,
        warnings,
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
    for e in &c.incomplete {
        text.push_str(&format!("\n  … {e}"));
    }
    for e in c.errors.iter().take(60) {
        text.push_str(&format!("\n  X {e}"));
    }
    for w in &c.warnings {
        text.push_str(&format!("\n  ! {w}"));
    }
    if c.errors.is_empty() && missing.is_empty() {
        text.push_str(&format!("\nWeiter: cargo xtask round review {name}"));
    }
    Ok(Report::new(
        text,
        json!({"complete": done, "batches": c.batches.len(), "people": c.results.len(), "missing": missing, "incomplete": c.incomplete, "errors": c.errors, "warnings": c.warnings}),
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
    /// Doubts about the evidence (`level: evidence`, or no level): these flag the change.
    pub unsure: Vec<String>,
    /// Choices within a supported range (`level: rounding`): shown and kept with the reason, no flag.
    pub weighed: Vec<String>,
    /// Why this item needs a decision; empty = accepted with the agent's reason.
    pub flags: Vec<String>,
}

/// The base record after the round's stored rules (what agents started from), and the rule changes.
fn prepared(round: &Round, base: &Value) -> Result<(Value, Vec<(String, &'static str)>), String> {
    let rules = round.rules()?;
    Ok(rules::apply(&rules, base, false))
}

/// The agent's record merged onto the prepared base: only the kind's fields change.
fn merged(fields: &[&str], add_sources: bool, prep: &Value, result: &Value) -> Value {
    let mut out = prep.clone();
    for f in fields {
        if let Some(v) = result.get(*f) {
            out[*f] = v.clone();
        }
    }
    if add_sources {
        let mut src: Vec<Value> = prep["sources"].as_array().cloned().unwrap_or_default();
        for s in result["sources"].as_array().into_iter().flatten() {
            if !src.contains(s) {
                src.push(s.clone());
            }
        }
        out["sources"] = Value::Array(src);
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
    let rebased: BTreeSet<String> = rebased_at(round).into_keys().collect();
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
        let m = merged(&round.fields(), round.adds_sources(), &prep, res);
        let notes = |list: &str, field: &str, part: &str| -> Vec<String> {
            res[list]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["field"].as_str() == Some(field))
                .filter_map(|c| c[part].as_str().map(String::from))
                .collect()
        };
        // `unsure` split by level: rounding is a choice within a supported range, everything else
        // (evidence, or no level) a doubt about the evidence.
        let doubts = |field: &str, rounding: bool| -> Vec<String> {
            res["unsure"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["field"].as_str() == Some(field))
                .filter(|c| (c["level"].as_str() == Some("rounding")) == rounding)
                .filter_map(|c| c["why"].as_str().map(String::from))
                .collect()
        };
        let fields = round.fields();
        for f in &fields {
            let (before, after) = (&prep[*f], &m[*f]);
            let unsure = doubts(f, false);
            let weighed = doubts(f, true);
            if before == after && unsure.is_empty() {
                continue;
            }
            let why = notes("changes", f, "why");
            let mut fl = if before == after {
                vec![]
            } else {
                flags(f, before, after)
            };
            // In research and rescore the evidence fields are the reason for the values; only
            // a text round changes them as its subject, and there they need their own why.
            let self_explaining = kind != Kind::Text
                && ["evidence", "note", "verified", "sources", "stances"].contains(f);
            if before != after && why.is_empty() && !self_explaining {
                fl.push("Änderung ohne Begründung".into());
            }
            // Dropped sources are a question; a reason for dropping them is the answer.
            if *f == "sources" && !why.is_empty() {
                fl.retain(|x| !x.ends_with("Quelle(n) entfallen"));
            }
            if !unsure.is_empty() {
                fl.push("Bearbeiter unsicher".into());
            }
            if rebased.contains(&key) && before != after {
                fl.push("Stand hat sich während der Runde geändert".into());
            }
            if let Some(errs) = Some(record::validate(&strip_private(&m))).filter(|e| !e.is_empty())
                && f == &fields[0]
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
                weighed,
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
                weighed: vec![],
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

/// Person key → time of the last rebase that changed their base.
fn rebased_at(round: &Round) -> BTreeMap<String, String> {
    std::fs::read_to_string(round.path("rebased.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// The last decision per change. A decision made before a rebase of that person was made against
/// a base that is gone, so it no longer counts.
fn latest_decisions(round: &Round) -> Result<BTreeMap<String, Value>, String> {
    let rebased = rebased_at(round);
    Ok(round
        .decisions()?
        .into_iter()
        .filter(|d| {
            let item = d["item"].as_str().unwrap_or_default();
            let key = item.split('.').next().unwrap_or_default();
            rebased
                .get(key)
                .is_none_or(|t| d["at"].as_str().unwrap_or_default() > t.as_str())
        })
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
        "# Durchsicht Runde {name}\n\n{} Änderungen, davon {} mit Markierung ({} noch offen).{}\n\n\
         Ohne Markierung wird die Änderung mit der Begründung des Bearbeiters übernommen. Entscheiden:\n\n    \
         cargo xtask round decide {name} ID --accept|--reject|--edit WERT --reason \"…\"\n\n",
        r.items.len(),
        flagged.len(),
        pending.len(),
        if round.cfg.rules.is_empty() {
            String::new()
        } else {
            format!(
                " {} Änderungen durch Regeln ({}).",
                r.rule_changes.len(),
                round.cfg.rules.join(", ")
            )
        },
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
            ("Abgewogen", &i.weighed),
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
        json!({"items": r.items.len(), "flagged": flagged.len(), "pending": pending.iter().map(|i| &i.id).collect::<Vec<_>>(), "flags": counts, "file": path, "changes": r.items}),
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
        // A pattern with * (key.*, *.sources) stands for every change of this round it matches.
        let mut out = vec![];
        for id in ids {
            if id.contains('*') {
                let re =
                    regex::Regex::new(&format!("^{}$", regex::escape(id).replace("\\*", "[^.]*")))
                        .map_err(|e| e.to_string())?;
                let m: Vec<String> = r
                    .items
                    .iter()
                    .filter(|i| re.is_match(&i.id))
                    .map(|i| i.id.clone())
                    .collect();
                if m.is_empty() {
                    return Err(format!("{id}: passt auf keine Änderung dieser Runde"));
                }
                out.extend(m);
            } else {
                out.push(id.clone());
            }
        }
        out.dedup();
        out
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
    let earlier = latest_decisions(&round)?;
    let replaced: Vec<String> = ids
        .iter()
        .filter(|id| {
            earlier
                .get(id.as_str())
                .is_some_and(|d| d["action"].as_str() != Some(act))
        })
        .map(|id| {
            let a = earlier[id.as_str()]["action"]
                .as_str()
                .unwrap_or("")
                .to_string();
            format!("{id} (war {a})")
        })
        .collect();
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
        format!(
            "{} Entscheidung(en) festgehalten: {act}.{}",
            ids.len(),
            if replaced.is_empty() {
                String::new()
            } else {
                format!(
                    "\nDavon ersetzen {} eine frühere Entscheidung: {}",
                    replaced.len(),
                    replaced.join(", ")
                )
            }
        ),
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
            None => ("accept".into(), "worker".into(), {
                let mut r = if i.why.is_empty() {
                    "Beleg der neuen Einordnung, mit ihren Werten übernommen".to_string()
                } else {
                    i.why.join(" ")
                };
                if !i.weighed.is_empty() {
                    r.push_str(&format!(" Abgewogen: {}", i.weighed.join(" ")));
                }
                r
            }),
        };
        match action.as_str() {
            "accept" => rec[&i.field] = i.after.clone(),
            "edit" => rec[&i.field] = d.map(|d| d["value"].clone()).unwrap_or(Value::Null),
            _ => {}
        }
        let mut row = json!({"person": i.key, "field": i.field, "action": action, "by": by, "reason": reason, "flags": i.flags});
        if by != "worker" && !i.why.is_empty() {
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
    if let Some(d) = round.dropped() {
        return Err(format!(
            "Runde {name} ist verworfen: {}",
            d["reason"].as_str().unwrap_or("")
        ));
    }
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
    } else if let Some(d) = round.dropped() {
        (
            format!("verworfen: {}", d["reason"].as_str().unwrap_or("")),
            String::new(),
        )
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

// ------------------------------------------------------------------ prompts, compare, rebase

pub fn write_prompts(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let n = round.batch_files("batches").len();
    if n == 0 {
        return Err(format!("keine Pakete (cargo xtask round batches {name})"));
    }
    let mut paths = vec![];
    for i in 1..=n {
        let r = prompt(ws, name, i)?;
        let p = round.path(&format!("prompts/batch_{i:02}.md"));
        write(&p, &r.text)?;
        paths.push(p);
    }
    let order = "Dein vollständiger Auftrag steht in der Datei DATEI. Lies sie zuerst ganz und führe den Auftrag genau so aus. \
                 Die Datei ist deine einzige Anleitung; lies und schreibe nur die Dateien, die sie nennt.";
    Ok(Report::new(
        format!(
            "{n} Aufträge geschrieben:\n{}\nJe Paket einen Subagenten starten mit:\n  {order}",
            paths
                .iter()
                .map(|p| format!("  {}", p.display()))
                .collect::<Vec<_>>()
                .join("\n")
        ),
        json!({"prompts": paths, "order": order}),
    ))
}

pub fn compare(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let r = review_data(&round)?;
    let axes = ["ki", "la", "hd", "ip", "ur"];
    let mut rows = vec![];
    let mut per_axis: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut text = String::new();
    for (key, (base, _, m)) in &r.records {
        if base.get("_round").is_none_or(Value::is_null) {
            continue;
        }
        let mut cells = vec![];
        for a in axes {
            let (o, n) = (base[a].as_f64(), m[a].as_f64());
            match (o, n) {
                (Some(o), Some(n)) => {
                    per_axis.entry(a).or_default().push((o, n));
                    if o * n < 0.0 {
                        *counts.entry(format!("{a} Vorzeichenwechsel")).or_default() += 1;
                    }
                }
                (Some(_), None) => *counts.entry(format!("{a} entfällt")).or_default() += 1,
                (None, Some(_)) => *counts.entry(format!("{a} neu")).or_default() += 1,
                _ => {}
            }
            let f = |v: Option<f64>| v.map(|x| format!("{x:+.1}")).unwrap_or_else(|| "–".into());
            if o.is_some() || n.is_some() {
                cells.push(format!("{a} {} → {}", f(o), f(n)));
            }
        }
        let conf = format!(
            "{} → {}",
            show_value(&base["confidence"]),
            show_value(&m["confidence"])
        );
        text.push_str(&format!(
            "{:<28} {}  (Konfidenz {conf})\n",
            base["name"].as_str().unwrap_or(key),
            cells.join(", ")
        ));
        rows.push(json!({"key": key, "before": axes.iter().map(|a| (a.to_string(), base[*a].clone())).collect::<Map<_, _>>(),
            "after": axes.iter().map(|a| (a.to_string(), m[*a].clone())).collect::<Map<_, _>>()}));
    }
    if rows.is_empty() {
        return Ok(Report::new(
            "Niemand in dieser Runde hatte schon eine Einordnung.",
            json!({"people": []}),
        ));
    }
    let mut summary = json!({});
    text.push_str("\nJe Achse (beide mit Wert):\n");
    for (a, pairs) in &per_axis {
        let n = pairs.len() as f64;
        let mad = pairs.iter().map(|(o, x)| (o - x).abs()).sum::<f64>() / n;
        let shift = pairs.iter().map(|(o, x)| x - o).sum::<f64>() / n;
        let r = corr(pairs);
        text.push_str(&format!(
            "  {a}: n = {}, mittlere Abweichung {mad:.2}, Verschiebung {shift:+.2}, r = {}\n",
            pairs.len(),
            r.map(|r| format!("{r:.2}")).unwrap_or_else(|| "–".into())
        ));
        summary[*a] = json!({"n": pairs.len(), "mean_abs_diff": mad, "shift": shift, "r": r});
    }
    for (k, n) in &counts {
        text.push_str(&format!("  {k}: {n}\n"));
    }
    write(&round.path("compare.txt"), &text)?;
    Ok(Report::new(
        text.trim_end().to_string(),
        json!({"people": rows, "axes": summary, "counts": counts}),
    ))
}

fn corr(p: &[(f64, f64)]) -> Option<f64> {
    if p.len() < 3 {
        return None;
    }
    let n = p.len() as f64;
    let (mx, my) = (
        p.iter().map(|x| x.0).sum::<f64>() / n,
        p.iter().map(|x| x.1).sum::<f64>() / n,
    );
    let cov: f64 = p.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let (vx, vy): (f64, f64) = (
        p.iter().map(|(x, _)| (x - mx).powi(2)).sum(),
        p.iter().map(|(_, y)| (y - my).powi(2)).sum(),
    );
    if vx == 0.0 || vy == 0.0 {
        None
    } else {
        Some(cov / (vx * vy).sqrt())
    }
}

pub async fn rebase(ws: &Workspace, name: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    let store = Store::open(ws).await?;
    let current = record::current(&store).await?;
    let mut base = round.base()?;
    let mut changed = rebased_at(&round);
    let at = now();
    let mut now_changed = vec![];
    for b in base.iter_mut() {
        let key = b["key"].as_str().unwrap_or_default().to_string();
        if let Some(c) = current.get(&key)
            && (!record::same(c, b) || c["_round"] != b["_round"])
        {
            now_changed.push(format!(
                "{key} ({} → {})",
                show_value(&b["_round"]),
                show_value(&c["_round"])
            ));
            *b = c.clone();
            changed.insert(key, at.clone());
        }
    }
    if now_changed.is_empty() {
        return Ok(Report::new(
            "Der Stand ist unverändert; nichts zu tun.",
            json!({"rebased": []}),
        ));
    }
    write_jsonl(&round.path("base.jsonl"), &base)?;
    write(
        &round.path("rebased.json"),
        &serde_json::to_string(&changed).unwrap(),
    )?;
    let _ = std::fs::remove_file(round.path("build.jsonl"));
    round.log("rebase", json!({"people": now_changed}))?;
    Ok(Report::new(
        format!(
            "Neuer Stand für {} Personen: {}.\nIhre Änderungen sind markiert und brauchen eine Entscheidung.\nWeiter: cargo xtask round review {name}",
            now_changed.len(),
            now_changed.join(", ")
        ),
        json!({"rebased": now_changed, "next": format!("cargo xtask round review {name}")}),
    ))
}

pub fn drop_round(ws: &Workspace, name: &str, reason: &str) -> Result<Report, String> {
    let round = Round::open(ws, name)?;
    if reason.trim().is_empty() {
        return Err("--reason darf nicht leer sein".into());
    }
    let d = json!({"at": now(), "reason": reason});
    write(
        &round.path("dropped.json"),
        &serde_json::to_string_pretty(&d).unwrap(),
    )?;
    round.log("drop", d.clone())?;
    Ok(Report::new(
        format!(
            "Runde {name} verworfen: {reason}\nDie Dateien bleiben in {}.",
            ws.show(&round.dir)
        ),
        json!({"dropped": d}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rescore_view_is_blind() {
        let r = json!({
            "name": "A B", "identity": "x", "affiliation": "y", "verified": "2026-12", "sources": ["https://s"],
            "ki": -1.0, "la": 0.5, "hd": 1.2, "confidence": "hoch",
            "evidence": "leicht links vom Grünen-Wert, bisher +1,5", "note": "Blind-Audit: bisher −1,0",
            "stances": [{"topic": "sozialstaat", "axis": "ki", "value": -1.0, "position": "p", "source": "https://s"},
                        {"topic": "nato_bundeswehr", "axis": "hd", "item": "service", "value": 1.0, "position": "q"}]
        });
        let v = view(Kind::Rescore, &r, &[]);
        let text = v.to_string();
        for leak in [
            "evidence",
            "note",
            "bisher",
            "Grünen-Wert",
            "confidence",
            "\"ki\"",
            "-1.0",
            "1.2",
        ] {
            assert!(!text.contains(leak), "{leak} in {text}");
        }
        assert_eq!(v["stances"][1]["item"], "service");
        assert!(v["stances"][0]["axis"].is_null() && v["stances"][0]["value"].is_null());
    }
}

#[cfg(test)]
mod tests_research {
    use super::*;

    #[test]
    fn research_view_has_sources_not_conclusions() {
        let r = json!({"name": "A", "identity": "x", "affiliation": "y", "sources": ["https://s"],
            "ki": 0.5, "evidence": "bisher +0,5", "stances": [{"position": "p", "value": 0.5}]});
        let v = view(Kind::Research, &r, &["Folge".into()]);
        assert_eq!(v["known_sources"], json!(["https://s"]));
        let t = v.to_string();
        for leak in ["evidence", "bisher", "stances", "\"ki\""] {
            assert!(!t.contains(leak), "{leak}");
        }
        assert!(
            view(Kind::Research, &json!({"name": "B", "sources": []}), &[])
                .get("known_sources")
                .is_none()
        );
    }
}
