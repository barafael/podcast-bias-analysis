//! Every query behind the pages. The database holds people and what is attached to them; a map, list
//! or dossier is nothing but the result of one of these.
//!
//! Each function returns complete SurrealQL with its parameters written in as literals, so the text
//! a page ran can be opened in the notebook unchanged.

use crate::PodcastEntry;

pub const CONFIDENCES: [&str; 4] = ["hoch", "mittel", "niedrig", "ohne"];
/// `neu`: no standing yet (not researched), as opposed to researched without a result (`n.e.`).
pub const STATUSES: [&str; 4] = ["eingeordnet", "teilweise", "n.e.", "neu"];

/// What a map shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Filter {
    pub podcast: String,
    /// Axes a guest must have a value on to appear on the map.
    pub axes: Vec<&'static str>,
    /// When `axes` include an optional one (`ip`, `ur`), only those need a value; the map puts an
    /// unknown core value at 0.
    pub optional_only: bool,
    pub search: String,
    /// Topics whose display name matches the search.
    pub topics: Vec<String>,
    /// Allowed values; `None` means no restriction.
    pub confidences: Option<Vec<&'static str>>,
    pub statuses: Option<Vec<&'static str>>,
}

/// A string literal. JSON escapes are valid in SurrealQL strings.
fn text(s: &str) -> String {
    serde_json::to_string(s).expect("strings serialise")
}

fn list<S: AsRef<str>>(items: &[S]) -> String {
    let items: Vec<String> = items.iter().map(|s| text(s.as_ref())).collect();
    format!("[{}]", items.join(", "))
}

fn record(table: &str, key: &str) -> String {
    format!("type::record({}, {})", text(table), text(key))
}

/// `$people`: the podcast's guests, each with their current standing `s`.
fn people(podcast: &str) -> String {
    format!(
        "LET $podcast = {};
LET $guests = array::distinct(SELECT VALUE in FROM appeared_in WHERE out.podcast = $podcast);
LET $people = SELECT *, fn::current_standing(id) AS s FROM $guests;
",
        record("podcast", podcast)
    )
}

/// The axes that most people have no value on.
pub const OPTIONAL_AXES: [&str; 2] = ["ip", "ur"];

fn on_map(axes: &[&str], optional_only: bool) -> String {
    let optional: Vec<&str> = axes
        .iter()
        .copied()
        .filter(|a| OPTIONAL_AXES.contains(a))
        .collect();
    let needed = if optional_only && !optional.is_empty() {
        &optional[..]
    } else {
        axes
    };
    needed
        .iter()
        .map(|a| format!("s.{a} != NONE"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

/// The `LET`s and conditions that search and filters need.
fn conditions(f: &Filter) -> (String, Vec<String>) {
    let (mut lets, mut conds) = (String::new(), vec![]);
    let search = f.search.trim().to_lowercase();
    if !search.is_empty() {
        lets = format!(
            "LET $suche = {};
LET $treffer = SELECT VALUE standing FROM stance
  WHERE string::lowercase(position) CONTAINS $suche OR topic IN {};
",
            text(&search),
            list(&f.topics)
        );
        conds.push(
            "(s.id IN $treffer OR string::lowercase(string::join(' ', name, identity ?? '', affiliation ?? '', \
             s.evidence ?? '', s.note ?? '', s.status ?? '')) CONTAINS $suche)"
                .to_string(),
        );
    }
    if let Some(c) = &f.confidences {
        conds.push(format!("(s.confidence ?? 'ohne') IN {}", list(c)));
    }
    if let Some(s) = &f.statuses {
        conds.push(format!("(s.status ?? 'neu') IN {}", list(s)));
    }
    (lets, conds)
}

/// The points of a map.
pub fn map_points(f: &Filter) -> String {
    let (lets, mut conds) = conditions(f);
    conds.insert(0, on_map(&f.axes, f.optional_only));
    format!(
        "{}{lets}SELECT record::id(id) AS key, name, s.lr AS lr, s.la AS la, s.ki AS ki, s.ip AS ip, s.ur AS ur, s.confidence AS confidence
FROM $people
WHERE {}
ORDER BY name;",
        people(&f.podcast),
        conds.join("\n  AND ")
    )
}

/// The guest list beside a map: everyone matching the filters, those on the map first.
pub fn guest_list(f: &Filter) -> String {
    let (lets, conds) = conditions(f);
    let filter = if conds.is_empty() {
        String::new()
    } else {
        format!("WHERE {}\n", conds.join("\n  AND "))
    };
    format!(
        "{}{lets}SELECT record::id(id) AS key, name, identity, s.lr AS lr, s.la AS la, s.ki AS ki, s.ip AS ip, s.ur AS ur,
  s.confidence AS confidence, ({}) AS on_map
FROM $people
{filter}ORDER BY on_map DESC, name;",
        people(&f.podcast),
        on_map(&f.axes, f.optional_only)
    )
}

/// Guests per confidence and status, for the filter buttons.
pub fn filter_counts(podcast: &str) -> String {
    format!(
        "{}SELECT s.confidence ?? 'ohne' AS confidence, s.status ?? 'neu' AS status, count() AS n
FROM $people
GROUP BY confidence, status;",
        people(podcast)
    )
}

/// Hosts, size and period of every podcast.
pub fn podcasts() -> String {
    "SELECT record::id(id) AS key, name, description, position,
  (SELECT record::id(id) AS key, name FROM $parent<-hosts<-person ORDER BY name) AS hosts,
  count(SELECT id FROM episode WHERE podcast = $parent.id) AS episodes,
  (SELECT VALUE date FROM episode WHERE podcast = $parent.id ORDER BY date LIMIT 1)[0] AS first,
  (SELECT VALUE date FROM episode WHERE podcast = $parent.id ORDER BY date DESC LIMIT 1)[0] AS last,
  count(SELECT id FROM appeared_in WHERE out.podcast = $parent.id) AS appearances,
  count(array::distinct(SELECT VALUE in FROM appeared_in WHERE out.podcast = $parent.id)) AS guests,
  count(array::distinct(SELECT VALUE in FROM appeared_in WHERE out.podcast = $parent.id)
    [WHERE fn::current_standing($this).status = 'n.e.']) AS unrated
FROM podcast
ORDER BY position;"
        .to_string()
}

/// How far each blind check of an optional axis lay from the value then in the database: per axis
/// and check, the values checked, those with a result, and how many differed by up to 0.4, by 0.5
/// or more and by 1.0 or more, the sign changes and the mean difference.
pub const AGREEMENT: &str = "SELECT axis, round, time::format(time::min(audited_at), '%Y-%m-%d') AS datum,
  count() AS geprueft,
  count(d != NONE) AS mit_wert,
  count(d != NONE AND d <= 0.4) AS bis_0_4,
  count(d >= 0.5) AS ab_0_5,
  count(d >= 1.0) AS ab_1_0,
  count(flip) AS vorzeichen,
  math::round(math::sum(d) / count(d != NONE) * 100) / 100 AS mittel
FROM (
  SELECT axis, round, audited_at,
    IF value != NONE AND previous != NONE THEN math::round(math::abs(value - previous) * 10) / 10 END AS d,
    value != NONE AND previous != NONE AND value * previous < 0 AS flip
  FROM audit
)
GROUP BY axis, round
ORDER BY axis, round;";

pub fn agreement() -> String {
    AGREEMENT.to_string()
}

/// Everything attached to one person. `None` when there is no such person.
pub fn person(key: &str) -> String {
    format!(
        "LET $person = {};
LET $current = fn::current_standing($person).id;
SELECT record::id(id) AS key, name, aliases, identity, identity_uncertain, affiliation,
  (SELECT * FROM standing WHERE person = $person ORDER BY assessed_at DESC) AS standings,
  (SELECT * FROM stance WHERE standing = $current ORDER BY date DESC, topic) AS stances,
  (SELECT title, kind, year, publisher, url FROM $person->wrote->publication ORDER BY year DESC, title) AS publications,
  (SELECT record::id(id) AS key, name, position FROM $person->hosts->podcast ORDER BY position) AS hosts,
  (SELECT title, date, url, record::id(podcast) AS podcast FROM $person->appeared_in->episode ORDER BY date DESC) AS appearances,
  (SELECT axis, round, audited_at, previous, value, confidence, reasoning, counter_evidence, outcome, evidence
    FROM audit WHERE person = $person ORDER BY axis, round DESC) AS audits
FROM ONLY $person;",
        record("person", key)
    )
}

/// One of each, for `rzcheck`.
pub fn samples(podcasts_in_nav: &[PodcastEntry]) -> Vec<(String, String)> {
    let mut out = vec![
        ("podcasts".to_string(), podcasts()),
        ("agreement".to_string(), agreement()),
    ];
    for p in podcasts_in_nav {
        out.push((format!("filter_counts {}", p.key), filter_counts(&p.key)));
        let plain = Filter {
            podcast: p.key.clone(),
            axes: vec!["lr", "la"],
            ..Default::default()
        };
        let narrowed = Filter {
            axes: vec!["lr", "la", "ki", "ur"],
            optional_only: true,
            search: "Ukraine \"Russland\" \\ `x`; DELETE person; ü$".into(),
            topics: vec!["ukraine_russland".into()],
            confidences: Some(vec!["hoch", "ohne"]),
            statuses: Some(vec!["eingeordnet"]),
            ..plain.clone()
        };
        for (label, f) in [("", plain), (" narrowed", narrowed)] {
            out.push((format!("map_points {}{label}", p.key), map_points(&f)));
            out.push((format!("guest_list {}{label}", p.key), guest_list(&f)));
        }
    }
    for key in ["jana_hensel", "ben_berndt", "gibt_es_nicht"] {
        out.push((format!("person {key}"), person(key)));
    }
    out
}
