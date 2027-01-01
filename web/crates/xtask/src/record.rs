//! A person's research record: the form in which standings are read, handed to agents and written.
//! Same fields and rules as the import format of the former `db.py` (README, „Einordnungen ergänzen“).

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::export::{create, key_of, py_json, rid};
use crate::store::Store;

pub const CORE_AXES: [&str; 3] = ["ki", "la", "hd"];
pub const AXES: [&str; 6] = ["ki", "la", "hd", "ip", "ur", "lr"];
pub const AXIS_NAMES: [(&str, &str); 6] = [
    ("ki", "kollektivistisch–individualistisch"),
    ("la", "liberal–autoritär"),
    ("hd", "Taube–Falke"),
    ("ip", "Israel/Palästina"),
    ("ur", "Ukraine/Russland"),
    ("lr", "links–rechts"),
];
pub const HD_ITEMS: [&str; 5] = ["spending", "service", "arms", "deterrence", "deployment"];
pub const CONFIDENCES: [&str; 3] = ["hoch", "mittel", "niedrig"];
pub const TOPICS: [&str; 16] = [
    "ukraine_russland",
    "usa_trump",
    "nato_bundeswehr",
    "israel_nahost",
    "china",
    "eu_integration",
    "migration",
    "innere_sicherheit",
    "buergerrechte",
    "sozialstaat",
    "steuern_finanzen",
    "wirtschaft_markt",
    "klima_energie",
    "gesellschaft_identitaet",
    "afd_brandmauer",
    "sonstiges",
];
/// The fields of a record, in the order they are written.
pub const FIELDS: [&str; 16] = [
    "name",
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
    "key",
];
const STANCE_FIELDS: [&str; 8] = [
    "topic", "axis", "item", "value", "position", "quote", "date", "source",
];

/// The database key of a name: lower case, umlauts spelled out, underscores (`person:jana_hensel`).
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    let mut depth = 0;
    for c in name.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            'ä' => s.push_str("ae"),
            'ö' => s.push_str("oe"),
            'ü' => s.push_str("ue"),
            'Ä' => s.push_str("Ae"),
            'Ö' => s.push_str("Oe"),
            'Ü' => s.push_str("Ue"),
            'ß' => s.push_str("ss"),
            c if c.is_ascii() => s.push(c),
            c => s.push_str(fold(c)),
        }
    }
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

/// Latin letters with diacritics as their base letter (what NFKD plus ASCII did in Python).
fn fold(c: char) -> &'static str {
    const MAP: &[(&str, &str)] = &[
        ("àáâãåāăą", "a"),
        ("ÀÁÂÃÅĀĂĄ", "A"),
        ("çćĉċč", "c"),
        ("ÇĆĈĊČ", "C"),
        ("ďđ", "d"),
        ("ĎĐ", "D"),
        ("èéêëēĕėęě", "e"),
        ("ÈÉÊËĒĔĖĘĚ", "E"),
        ("ĝğġģ", "g"),
        ("ĜĞĠĢ", "G"),
        ("ìíîïĩīĭįı", "i"),
        ("ÌÍÎÏĨĪĬĮİ", "I"),
        ("ķ", "k"),
        ("Ķ", "K"),
        ("ĺļľŀł", "l"),
        ("ĹĻĽĿŁ", "L"),
        ("ñńņňŉ", "n"),
        ("ÑŃŅŇ", "N"),
        ("òóôõøōŏő", "o"),
        ("ÒÓÔÕØŌŎŐ", "O"),
        ("ŕŗř", "r"),
        ("ŔŖŘ", "R"),
        ("śŝşšș", "s"),
        ("ŚŜŞŠȘ", "S"),
        ("ţťțŧ", "t"),
        ("ŢŤȚŦ", "T"),
        ("ùúûũūŭůűų", "u"),
        ("ÙÚÛŨŪŬŮŰŲ", "U"),
        ("ýÿ", "y"),
        ("ÝŸ", "Y"),
        ("źżž", "z"),
        ("ŹŻŽ", "Z"),
    ];
    MAP.iter()
        .find(|(from, _)| from.contains(c))
        .map(|(_, to)| *to)
        .unwrap_or("")
}

pub fn without_title(name: &str) -> String {
    let mut s = name.trim();
    loop {
        let t = s
            .strip_prefix("Prof.")
            .or_else(|| s.strip_prefix("Dr."))
            .map(str::trim_start);
        match t {
            Some(t) => s = t,
            None => return s.trim().to_string(),
        }
    }
}

fn is_axis(v: &Value) -> bool {
    v.is_null() || v.as_f64().is_some_and(|f| (-2.0..=2.0).contains(&f))
}

pub fn is_url(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        (s.starts_with("http://") || s.starts_with("https://"))
            && !s.contains("vertexaisearch.cloud.google.com")
    })
}

fn has(r: &Map<String, Value>, k: &str) -> bool {
    r.get(k).is_some_and(|v| !v.is_null())
}

/// Problems with one record, as sentences (empty when it is fine).
pub fn validate(r: &Value) -> Vec<String> {
    let Some(r) = r.as_object() else {
        return vec!["Eintrag ist kein Objekt".into()];
    };
    if r.get("name")
        .and_then(Value::as_str)
        .is_none_or(|n| slug(n).is_empty())
    {
        return vec!["Eintrag ohne Namen".into()];
    }
    let mut errors: Vec<String> = [
        "identity",
        "affiliation",
        "confidence",
        "evidence",
        "note",
        "verified",
        "sources",
        "stances",
        "ki",
        "la",
        "hd",
    ]
    .iter()
    .filter(|k| !r.contains_key(**k))
    .map(|k| format!("Feld {k} fehlt"))
    .collect();
    let mut sources: Vec<&str> = vec![];
    match r.get("sources") {
        Some(Value::Array(a)) if a.iter().all(is_url) => {
            sources = a.iter().filter_map(Value::as_str).collect()
        }
        None | Some(Value::Null) => {}
        _ => errors.push("sources müssen kanonische http(s)-URLs sein".into()),
    }
    let mut unique = sources.clone();
    unique.sort();
    unique.dedup();
    if unique.len() != sources.len() {
        errors.push("doppelte URL in sources".into());
    }
    if !matches!(
        r.get("verified"),
        None | Some(Value::Null) | Some(Value::Array(_))
    ) {
        errors.push("verified ist keine Liste".into());
    }
    for a in AXES {
        if let Some(v) = r.get(a)
            && !is_axis(v)
        {
            errors.push(format!("ungültiger Wert {a}={v}"));
        }
    }
    let rated = AXES.iter().any(|a| has(r, a));
    let core = CORE_AXES.iter().any(|a| has(r, a));
    let conf = r.get("confidence").and_then(Value::as_str);
    if has(r, "confidence") && !conf.is_some_and(|c| CONFIDENCES.contains(&c)) {
        errors.push(format!("confidence={}", r["confidence"]));
    }
    if core != has(r, "confidence") {
        errors.push(
            "confidence muss genau dann gesetzt sein, wenn eine Kernachse gesetzt ist".into(),
        );
    }
    if rated && sources.is_empty() {
        errors.push("Achsenwerte ohne Quelle".into());
    }
    if rated
        && r.get("evidence")
            .and_then(Value::as_str)
            .is_none_or(|e| e.trim().is_empty())
    {
        errors.push("Achsenwerte ohne Begründung".into());
    }
    let stances = match r.get("stances") {
        None | Some(Value::Null) => return errors,
        Some(Value::Array(a)) => a,
        _ => {
            errors.push("stances ist keine Liste".into());
            return errors;
        }
    };
    for (i, s) in stances.iter().enumerate() {
        let i = i + 1;
        let Some(s) = s.as_object() else {
            errors.push(format!("Position {i}: kein Objekt"));
            continue;
        };
        let get = |k: &str| s.get(k).filter(|v| !v.is_null());
        if !get("topic")
            .and_then(Value::as_str)
            .is_some_and(|t| TOPICS.contains(&t))
        {
            errors.push(format!(
                "Position {i}: topic={}",
                get("topic").unwrap_or(&Value::Null)
            ));
        }
        if get("position")
            .and_then(Value::as_str)
            .is_none_or(|p| p.trim().is_empty())
        {
            errors.push(format!("Position {i}: position fehlt"));
        }
        match get("axis").and_then(Value::as_str) {
            None if get("value").is_some() => errors.push(format!("Position {i}: value ohne axis")),
            None => {}
            Some(a) if !AXES.contains(&a) || get("value").is_none_or(|v| !is_axis(v)) => errors
                .push(format!(
                    "Position {i}: axis={a}, value={}",
                    get("value").unwrap_or(&Value::Null)
                )),
            Some(_) => {}
        }
        let hd = get("axis").and_then(Value::as_str) == Some("hd");
        match get("item").and_then(Value::as_str) {
            Some(_) if !hd => errors.push(format!("Position {i}: item nur bei axis hd")),
            None if hd => errors.push(format!("Position {i}: axis hd braucht ein item")),
            Some(it) if !HD_ITEMS.contains(&it) => errors.push(format!("Position {i}: item={it}")),
            _ => {}
        }
        if let Some(src) = get("source").and_then(Value::as_str)
            && !sources.contains(&src)
        {
            errors.push(format!("Position {i}: source fehlt in sources"));
        }
    }
    errors
}

/// A record with every field present and in order; missing stance fields become null.
pub fn normalize(r: &Value) -> Value {
    let mut out = Map::new();
    for k in FIELDS {
        let v = r.get(k).cloned().unwrap_or(Value::Null);
        let v = match (k, v) {
            ("verified" | "sources" | "stances", Value::Null) => json!([]),
            ("evidence" | "note", Value::Null) => json!(""),
            ("identity_uncertain", Value::Null) => json!(false),
            ("stances", Value::Array(a)) => Value::Array(
                a.iter()
                    .map(|s| {
                        let mut o = Map::new();
                        for f in STANCE_FIELDS {
                            let x = s.get(f).cloned().unwrap_or(Value::Null);
                            o.insert(
                                f.into(),
                                if f == "date" && !x.is_null() {
                                    Value::String(str_of(&x))
                                } else {
                                    x
                                },
                            );
                        }
                        Value::Object(o)
                    })
                    .collect(),
            ),
            (_, v) => v,
        };
        if k == "key" && v.is_null() {
            continue;
        }
        out.insert(k.into(), v);
    }
    Value::Object(out)
}

fn str_of(v: &Value) -> String {
    v.as_str()
        .map(str::to_string)
        .unwrap_or_else(|| v.to_string())
}

/// People by the slug of their name and every alias → key.
pub async fn people_by_slug(store: &Store) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for p in store
        .select("SELECT record::id(id) AS key, name, aliases FROM person;")
        .await?
    {
        let key = p["key"].as_str().unwrap_or_default().to_string();
        out.insert(key.clone(), key.clone());
        for n in std::iter::once(&p["name"]).chain(p["aliases"].as_array().into_iter().flatten()) {
            if let Some(n) = n.as_str() {
                out.insert(slug(n), key.clone());
            }
        }
    }
    Ok(out)
}

/// The current standing of every person that has one, as records, by key.
pub async fn current(store: &Store) -> Result<BTreeMap<String, Value>, String> {
    let rows = store
        .select(
            "SELECT record::id(id) AS key, name, identity, identity_uncertain, affiliation, \
             fn::current_standing(id) AS s FROM person WHERE fn::current_standing(id) != NONE;",
        )
        .await?;
    let mut stances: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for s in store
        .select("SELECT *, <string> standing AS sid FROM stance ORDER BY id;")
        .await?
    {
        stances
            .entry(s["sid"].as_str().unwrap_or_default().to_string())
            .or_default()
            .push(s);
    }
    let mut out = BTreeMap::new();
    for row in rows {
        let s = &row["s"];
        let sid = s["id"].as_str().map(rid).unwrap_or_default();
        let sid_plain = s["id"].as_str().unwrap_or_default().to_string();
        let st: Vec<Value> = stances
            .get(&sid_plain)
            .or_else(|| stances.get(&sid))
            .or_else(|| stances.get(&sid.replace('`', "")))
            .cloned()
            .unwrap_or_default();
        let mut r = Map::new();
        for k in ["name", "identity", "identity_uncertain", "affiliation"] {
            r.insert(k.into(), row[k].clone());
        }
        for a in ["ki", "la", "hd", "ip", "ur"] {
            r.insert(a.into(), s.get(a).cloned().unwrap_or(Value::Null));
        }
        for k in ["confidence", "evidence", "note", "verified", "sources"] {
            r.insert(k.into(), s.get(k).cloned().unwrap_or(Value::Null));
        }
        r.insert("stances".into(), Value::Array(st));
        r.insert("key".into(), row["key"].clone());
        r.insert("_round".into(), s["round"].clone());
        r.insert("_assessed_at".into(), s["assessed_at"].clone());
        let key = row["key"].as_str().unwrap_or_default().to_string();
        let mut n = normalize(&Value::Object(r.clone()));
        for k in ["_round", "_assessed_at"] {
            n[k] = r[k].clone();
        }
        out.insert(key, n);
    }
    Ok(out)
}

/// Whether two records say the same (axes, confidence, texts, sources, positions).
pub fn same(a: &Value, b: &Value) -> bool {
    let comparable = |r: &Value| {
        let n = normalize(r);
        let mut v: Vec<Value> = [
            "ki",
            "la",
            "hd",
            "ip",
            "ur",
            "confidence",
            "evidence",
            "note",
            "sources",
            "verified",
        ]
        .iter()
        .map(|k| n[*k].clone())
        .collect();
        let mut st: Vec<String> = n["stances"]
            .as_array()
            .unwrap()
            .iter()
            .map(py_json)
            .collect();
        st.sort();
        v.push(json!(st));
        v
    };
    comparable(a) == comparable(b)
}

fn round2(v: &Value) -> Value {
    match v.as_f64() {
        Some(f) => json!((f * 100.0).round() / 100.0),
        None => Value::Null,
    }
}

/// The statements that store one record as the standing of `round` (person, standing, stances).
pub fn statements(
    key: &str,
    round: &str,
    assessed_at: &str,
    r: &Value,
    is_new: bool,
) -> Vec<String> {
    let mut out = vec![];
    let text = |v: &Value| {
        if v.is_null() || v == "" {
            "NONE".to_string()
        } else {
            py_json(v)
        }
    };
    if is_new {
        let mut p = Map::new();
        p.insert("id".into(), json!(format!("person:{key}")));
        for k in ["name", "identity", "identity_uncertain", "affiliation"] {
            p.insert(k.into(), r[k].clone());
        }
        out.push(create("person", &p));
    } else {
        out.push(format!(
            "UPDATE {} SET identity = {}, identity_uncertain = {}, affiliation = {};",
            rid(&format!("person:{key}")),
            text(&r["identity"]),
            r["identity_uncertain"].as_bool().unwrap_or(false),
            text(&r["affiliation"]),
        ));
    }
    let sid = format!("standing:{key}__{round}");
    let mut s = Map::new();
    s.insert("id".into(), json!(sid));
    s.insert("person".into(), json!(format!("person:{key}")));
    s.insert("round".into(), json!(round));
    s.insert("assessed_at".into(), json!(assessed_at));
    for a in AXES {
        s.insert(a.into(), round2(r.get(a).unwrap_or(&Value::Null)));
    }
    for k in ["confidence", "evidence", "note", "verified", "sources"] {
        s.insert(k.into(), r[k].clone());
    }
    out.push(create("standing", &s));
    for (i, st) in r["stances"].as_array().into_iter().flatten().enumerate() {
        let mut o = Map::new();
        o.insert(
            "id".into(),
            json!(format!("stance:{key}__{round}__{:02}", i + 1)),
        );
        o.insert("person".into(), json!(format!("person:{key}")));
        o.insert("standing".into(), json!(sid));
        for f in ["topic", "axis", "item", "position", "quote", "source"] {
            o.insert(f.into(), st[f].clone());
        }
        o.insert("value".into(), round2(&st["value"]));
        o.insert(
            "date".into(),
            if st["date"].is_null() {
                Value::Null
            } else {
                json!(str_of(&st["date"]))
            },
        );
        out.push(create("stance", &o));
    }
    out
}

/// A key for an agent-facing file: the person's key if known, else the slug of the name.
pub fn key_for(name: &str, known: &BTreeMap<String, String>) -> String {
    known
        .get(&slug(name))
        .cloned()
        .unwrap_or_else(|| slug(name))
}

pub fn plain_key(v: &str) -> String {
    key_of(v).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slug("Jana Hensel"), "jana_hensel");
        assert_eq!(slug("Jörg Sprave"), "joerg_sprave");
        assert_eq!(slug("Düzen Tekkal"), "duezen_tekkal");
        assert_eq!(slug("Jan „Monchi“ Gorkow"), "jan_monchi_gorkow");
        assert_eq!(slug("Karl Lauterbach (SPD)"), "karl_lauterbach");
        assert_eq!(slug("Marcin Zabiński"), "marcin_zabinski");
        assert_eq!(slug("Straße"), "strasse");
    }

    #[test]
    fn titles() {
        assert_eq!(without_title("Prof. Dr. Carlo Masala"), "Carlo Masala");
    }

    #[test]
    fn validation() {
        let mut r = json!({"name": "A B", "identity": "x", "affiliation": null, "ki": 0.5, "la": null, "hd": null,
            "confidence": "mittel", "evidence": "e", "note": "", "verified": [], "sources": ["https://a"],
            "stances": [{"topic": "migration", "axis": "hd", "value": 1.0, "position": "p", "source": "https://b"}]});
        let e = validate(&r);
        assert!(e.iter().any(|x| x.contains("item")), "{e:?}");
        assert!(e.iter().any(|x| x.contains("source fehlt")), "{e:?}");
        r["stances"] = json!([]);
        assert!(validate(&r).is_empty());
        r["confidence"] = Value::Null;
        assert!(!validate(&r).is_empty());
    }
}
