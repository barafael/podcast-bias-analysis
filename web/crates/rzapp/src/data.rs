//! What the queries in `rzcore::queries` return, and how values are worded.

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Stance {
    pub topic: String,
    pub axis: Option<String>,
    /// Which of the five hawk-dove questions, only with axis `hd`.
    #[serde(default)]
    pub item: Option<String>,
    pub value: Option<f64>,
    pub position: String,
    pub quote: Option<String>,
    pub date: Option<String>,
    pub source: Option<String>,
}

/// One judgement of a person, from one research round.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Standing {
    pub round: String,
    pub assessed_at: String,
    pub hd: Option<f64>,
    pub ki: Option<f64>,
    pub la: Option<f64>,
    /// Israel/Palestine; optional and not part of `status` or `confidence`.
    pub ip: Option<f64>,
    /// Ukraine/Russia; optional like `ip`.
    pub ur: Option<f64>,
    pub status: String,
    pub confidence: Option<String>,
    pub evidence: Option<String>,
    pub note: Option<String>,
    #[serde(default)]
    pub verified: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Publication {
    pub title: String,
    pub kind: String,
    pub year: Option<i32>,
    pub publisher: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Appearance {
    pub title: String,
    pub date: String,
    pub url: Option<String>,
    /// Key of the podcast.
    pub podcast: String,
}

/// Key and name of a linked record.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Named {
    pub key: String,
    pub name: String,
}

/// `queries::person`: a person and everything attached to them.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Person {
    pub key: String,
    pub name: String,
    pub identity: Option<String>,
    pub identity_uncertain: bool,
    pub affiliation: Option<String>,
    /// Newest first; empty when not researched yet.
    pub standings: Vec<Standing>,
    /// Positions behind the current standing.
    pub stances: Vec<Stance>,
    pub publications: Vec<Publication>,
    pub hosts: Vec<Named>,
    pub appearances: Vec<Appearance>,
    /// Blind checks of the axis values, by axis, newest first.
    #[serde(default)]
    pub audits: Vec<Audit>,
}

/// One blind check of an axis value by independent web research.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Audit {
    pub axis: String,
    pub round: u32,
    pub audited_at: String,
    /// The value in the database at the time; the auditors did not know it.
    pub previous: Option<f64>,
    pub value: Option<f64>,
    pub confidence: Option<String>,
    pub reasoning: String,
    pub counter_evidence: Option<String>,
    pub outcome: String,
    #[serde(default)]
    pub evidence: Vec<AuditEvidence>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AuditEvidence {
    pub position: String,
    pub date: Option<String>,
    pub source: String,
    pub page_opened: bool,
    pub direction: Option<String>,
}

/// `queries::map_points`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct MapPoint {
    pub key: String,
    pub name: String,
    pub hd: Option<f64>,
    pub la: Option<f64>,
    pub ki: Option<f64>,
    pub ip: Option<f64>,
    pub ur: Option<f64>,
    pub confidence: Option<String>,
}

/// `queries::guest_list`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Guest {
    pub key: String,
    pub name: String,
    pub identity: Option<String>,
    pub hd: Option<f64>,
    pub la: Option<f64>,
    pub ki: Option<f64>,
    pub ip: Option<f64>,
    pub ur: Option<f64>,
    pub confidence: Option<String>,
    pub on_map: bool,
}

/// `queries::filter_counts`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FilterCount {
    pub confidence: String,
    pub status: String,
    pub n: usize,
}

/// `queries::agreement`: one blind check of one optional axis.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Agreement {
    pub axis: String,
    pub round: u32,
    pub datum: String,
    pub geprueft: u64,
    pub mit_wert: u64,
    pub bis_0_4: u64,
    pub ab_0_5: u64,
    pub ab_1_0: u64,
    pub vorzeichen: u64,
    pub mittel: Option<f64>,
}

/// `queries::podcasts`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Podcast {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub hosts: Vec<Named>,
    pub episodes: u64,
    pub first: Option<String>,
    pub last: Option<String>,
    pub appearances: u64,
    pub guests: u64,
    pub unrated: u64,
}

impl Podcast {
    /// `2025–2026`
    pub fn period(&self) -> String {
        let year = |d: &Option<String>| {
            d.as_deref()
                .unwrap_or("")
                .chars()
                .take(4)
                .collect::<String>()
        };
        let (first, last) = (year(&self.first), year(&self.last));
        if first == last {
            first
        } else {
            format!("{first}–{last}")
        }
    }
}

/// The CSS and display name of a confidence.
pub fn conf_label(confidence: Option<&str>) -> &'static str {
    match confidence {
        Some("hoch") => "hoch",
        Some("mittel") => "mittel",
        Some("niedrig") => "niedrig",
        _ => "ohne",
    }
}

/// `2026-12-14T07:19:29Z` -> `14.12.2026`
pub fn german_date(iso: &str) -> String {
    let mut parts = iso.get(..10).unwrap_or(iso).split('-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(y), Some(m), Some(d)) => format!("{d}.{m}.{y}"),
        _ => iso.to_string(),
    }
}

const TOPICS: [&str; 16] = [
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

/// Topics whose display name contains the search text.
pub fn topics_matching(search: &str) -> Vec<String> {
    let q = search.trim().to_lowercase();
    TOPICS
        .iter()
        .filter(|t| !q.is_empty() && topic_label(t).to_lowercase().contains(&q))
        .map(|t| t.to_string())
        .collect()
}

/// The hawk-dove question a stance answers.
pub fn item_label(item: &str) -> &'static str {
    match item {
        "spending" => "Verteidigungsausgaben",
        "service" => "Wehrdienst",
        "arms" => "Waffenlieferungen",
        "deterrence" => "Abschreckung",
        "deployment" => "Auslandseinsätze",
        _ => "",
    }
}

pub fn topic_label(topic: &str) -> &'static str {
    match topic {
        "ukraine_russland" => "Ukraine & Russland",
        "usa_trump" => "USA & Trump",
        "nato_bundeswehr" => "NATO & Bundeswehr",
        "israel_nahost" => "Israel & Nahost",
        "china" => "China",
        "eu_integration" => "EU & Europa",
        "migration" => "Migration",
        "innere_sicherheit" => "Innere Sicherheit",
        "buergerrechte" => "Bürgerrechte",
        "sozialstaat" => "Sozialstaat",
        "steuern_finanzen" => "Steuern & Finanzen",
        "wirtschaft_markt" => "Wirtschaft & Markt",
        "klima_energie" => "Klima & Energie",
        "gesellschaft_identitaet" => "Gesellschaft",
        "afd_brandmauer" => "AfD & Brandmauer",
        _ => "Sonstiges",
    }
}

/// One axis: key, name, and the words for its two ends.
pub struct Axis {
    pub key: &'static str,
    pub name: &'static str,
    pub low: &'static str,
    pub high: &'static str,
    /// Not part of `status` or `confidence`; most people have no value.
    pub optional: bool,
}

pub const AXES: [Axis; 5] = [
    Axis {
        key: "hd",
        name: "Taube ↔ Falke",
        low: "Taube",
        high: "Falke",
        optional: false,
    },
    Axis {
        key: "la",
        name: "Liberal ↔ Autoritär",
        low: "liberal",
        high: "autoritär",
        optional: false,
    },
    Axis {
        key: "ki",
        name: "Kollektiv ↔ Individualistisch",
        low: "kollektiv",
        high: "individualistisch",
        optional: false,
    },
    Axis {
        key: "ip",
        name: "Israel / Palästina",
        low: "pro-palästinensisch",
        high: "pro-israelisch",
        optional: true,
    },
    Axis {
        key: "ur",
        name: "Ukraine / Russland",
        low: "russlandnah",
        high: "pro-ukrainisch",
        optional: true,
    },
];

/// Left-right, collected up to round r9 and no longer shown on the maps; only older audits refer to it.
pub const LEGACY_LR: Axis = Axis {
    key: "lr",
    name: "Links ↔ Rechts (bis r9)",
    low: "links",
    high: "rechts",
    optional: false,
};

pub fn axis(key: &str) -> &'static Axis {
    if key == "lr" {
        return &LEGACY_LR;
    }
    AXES.iter().find(|a| a.key == key).unwrap_or(&AXES[0])
}

/// A value with the end it leans to, e.g. `Falke +0.9`, for pills.
pub fn axis_pill(key: &str, v: f64) -> String {
    let a = axis(key);
    let end = if v.abs() < 0.05 {
        if a.optional { "ausgewogen" } else { "Mitte" }
    } else if v < 0.0 {
        a.low
    } else {
        a.high
    };
    format!("{end} {}", signed(v))
}

pub fn axis_word(axis: &str, v: f64) -> &'static str {
    let bucket = if v <= -1.4 {
        -2
    } else if v <= -0.35 {
        -1
    } else if v < 0.35 {
        0
    } else if v < 1.4 {
        1
    } else {
        2
    };
    match (axis, bucket) {
        ("lr", -2) => "links",
        ("lr", -1) => "eher links",
        ("lr", 0) => "Mitte",
        ("lr", 1) => "eher rechts",
        ("lr", _) => "rechts",
        ("hd", -2) => "Taube",
        ("hd", -1) => "eher Taube",
        ("hd", 0) => "Mitte",
        ("hd", 1) => "eher Falke",
        ("hd", _) => "Falke",
        ("la", -2) => "liberal",
        ("la", -1) => "eher liberal",
        ("la", 0) => "Mitte",
        ("la", 1) => "eher autoritär",
        ("la", _) => "autoritär",
        ("ki", -2) => "kollektivistisch",
        ("ki", -1) => "eher kollektivistisch",
        ("ki", 0) => "Mitte",
        ("ki", 1) => "eher individualistisch",
        ("ki", _) => "individualistisch",
        ("ip", -2) => "pro-palästinensisch",
        ("ip", -1) => "eher pro-palästinensisch",
        ("ip", 0) => "ausgewogen",
        ("ip", 1) => "eher pro-israelisch",
        ("ip", _) => "pro-israelisch",
        ("ur", -2) => "russlandnah",
        ("ur", -1) => "eher russlandnah",
        ("ur", 0) => "ausgewogen",
        ("ur", 1) => "eher pro-ukrainisch",
        ("ur", _) => "pro-ukrainisch",
        _ => "",
    }
}

pub fn signed(v: f64) -> String {
    let v = if v.abs() < 0.05 { 0.0 } else { v };
    if v > 0.0 {
        format!("+{v:.1}")
    } else if v < 0.0 {
        format!("−{:.1}", -v)
    } else {
        "0.0".to_string()
    }
}
