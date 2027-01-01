//! The rounds that ran before xtask (r1–r11), recorded once as `round` records so every standing
//! links to a goal and a method. Their decisions were not recorded one by one; the archive folders
//! hold what there is.

use serde_json::{Map, json};

use crate::Report;
use crate::export::create;
use crate::store::{Store, Workspace};

/// name, kind, goal, archive folder.
const EARLIER: [(&str, &str, &str, &str); 11] = [
    (
        "r1",
        "research",
        "Erste Web-Recherche der RONZHEIMER.-Gäste; Außenpolitik nur als Kontext, ganzzahlige Werte",
        "archive/r1",
    ),
    (
        "r2",
        "research",
        "Zweite Web-Recherche: Außenpolitik fließt in die Achsen ein",
        "archive/research",
    ),
    (
        "r3",
        "research",
        "Werte als Kommazahlen, belegte Einzelpositionen; {ungeskriptet} und Jung & Naiv ergänzt, Blind-Audit",
        "archive/research",
    ),
    (
        "r4",
        "rescore",
        "Achse Israel/Palästina aus den erfassten Positionen zu israel_nahost, ohne neue Recherche",
        "archive/ip_axis",
    ),
    (
        "r5",
        "research",
        "Jung & Naiv: Ergebnisse des zweiten Blind-Audits übernommen",
        "archive/research/jungundnaiv",
    ),
    (
        "r6",
        "audit",
        "Israel/Palästina: zweites Blind-Audit, sechs Werte übernommen",
        "archive/ip_axis",
    ),
    (
        "r7",
        "audit",
        "Blind-Audit der Achsen Ukraine/Russland und Israel/Palästina, übernommene Werte",
        "archive/topic_audit_2026-12-18",
    ),
    (
        "r8",
        "audit",
        "Nachprüfung der 13 Fälle ohne Prüfwert aus r7",
        "archive/topic_audit_2026-12-18/nachpruefung",
    ),
    (
        "r9",
        "rescore",
        "Kernachsen an den Parteiwerten des Chapel Hill Expert Survey 2024 neu kalibriert, nur aus den gespeicherten Belegen",
        "archive/recalibration_2026-12-20",
    ),
    (
        "r10",
        "research",
        "Achse Taube–Falke recherchiert (fünf Fragen); links–rechts entfällt",
        "archive/hd_axis",
    ),
    (
        "r11",
        "text",
        "Begründungen ohne Achsenkürzel und ohne links–rechts, nur Sprache",
        "archive/text_round_r11",
    ),
];

pub async fn migrate(ws: &Workspace, dry_run: bool) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let mut stmts = vec![];
    let mut done = vec![];
    for (name, kind, goal, method) in EARLIER {
        if !store
            .select(&format!("SELECT VALUE id FROM round:`{name}`;"))
            .await?
            .is_empty()
        {
            continue;
        }
        let s = store
            .select(&format!("SELECT count() AS n, time::max(assessed_at) AS at FROM standing WHERE round = '{name}' GROUP ALL;"))
            .await?;
        let Some(s) = s.first() else { continue };
        let mut r = Map::new();
        r.insert("id".into(), json!(format!("round:{name}")));
        r.insert("kind".into(), json!(kind));
        r.insert("goal".into(), json!(goal));
        r.insert("method".into(), json!(method));
        r.insert("applied_at".into(), s["at"].clone());
        r.insert("people".into(), s["n"].clone());
        stmts.push(create("round", &r));
        done.push(name);
    }
    if done.is_empty() {
        return Ok(Report::new(
            "Alle früheren Runden sind schon erfasst.",
            json!({"added": []}),
        ));
    }
    if dry_run {
        return Ok(Report::new(
            format!("Probelauf: würde {} erfassen.", done.join(", ")),
            json!({"added": done, "dry_run": true}),
        ));
    }
    store.transaction(&stmts).await?;
    let (version, _) = store.export(ws).await?;
    Ok(Report::new(
        format!("Erfasst: {}. Export Version {version}.", done.join(", ")),
        json!({"added": done, "version": version}),
    ))
}
