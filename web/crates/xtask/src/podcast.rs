//! Podcasts, their episodes and guest lists.
//!
//! ```text
//! podcast add KEY NAME --host NAME      the podcast and its hosts
//! podcast feed KEY --url URL --found-via "…"  the feed, and how it was found
//! podcast fetch KEY --url URL|--file F  episodes from the RSS feed (facts, no judgement: written at once)
//! podcast guests batches KEY            episodes without a guest list, for agents
//! podcast guests prompt KEY N           the agent's prompt
//! podcast guests check KEY              results complete?
//! podcast guests decide KEY ID …        decide flagged names (unsure, close to a known person)
//! podcast guests apply KEY --round NAME people and appearances, every name with its reason
//! ```
//!
//! Folder: `podcasts/KEY/guests/{batches,results}/`, `decisions.jsonl`, `log.jsonl`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::Report;
use crate::export::{create, py_json};
use crate::record::{self, slug, without_title};
use crate::store::{Store, Workspace, write};
use crate::util::{append_jsonl, datetime, now, read_jsonl, today, write_jsonl};

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// A new podcast with its hosts (hosts become people; they are never counted as guests).
    Add {
        key: String,
        name: String,
        #[arg(long = "host", required = true)]
        hosts: Vec<String>,
        #[arg(long)]
        feed: Option<String>,
        /// How the feed was found (e.g. "Apple iTunes-Suche, Treffer RONZHEIMER."); required with --feed.
        #[arg(long)]
        found_via: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
    /// Set the feed `fetch` reads, and record how it was found. Earlier feeds stay in the list.
    Feed {
        key: String,
        #[arg(long)]
        url: String,
        #[arg(long)]
        found_via: String,
    },
    /// Episodes from the RSS feed; existing ones (by guid) are kept as they are.
    Fetch {
        key: String,
        /// Feed URL; default: the podcast's feed_url. Follows rel="next" pages.
        #[arg(long)]
        url: Option<String>,
        /// A saved feed instead of the web.
        #[arg(long)]
        file: Option<PathBuf>,
        /// Only episodes from this date on (YYYY-MM-DD).
        #[arg(long)]
        since: Option<String>,
        /// Only episodes up to this date (YYYY-MM-DD).
        #[arg(long)]
        until: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Guest lists: agents read title and description of each episode and name the guests.
    #[command(subcommand)]
    Guests(GuestCmd),
}

#[derive(clap::Subcommand)]
pub enum GuestCmd {
    /// Batches of episodes that have no guest list yet.
    Batches {
        key: String,
        #[arg(long, default_value_t = 60)]
        size: usize,
    },
    Prompt {
        key: String,
        n: usize,
    },
    Check {
        key: String,
    },
    /// Flagged names: unsure, or close to a known person. IDs from `podcast guests check`.
    Decide {
        key: String,
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long, group = "act")]
        accept: bool,
        #[arg(long, group = "act")]
        reject: bool,
        /// Use this person instead (name or key of a known person, or the corrected name).
        #[arg(long, group = "act")]
        edit: Option<String>,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "human")]
        by: String,
    },
    /// Write people and appearances, with a round record (kind import) and one decision per name.
    Apply {
        key: String,
        /// Name of the import round, e.g. g1.
        #[arg(long)]
        round: String,
        #[arg(long)]
        dry_run: bool,
    },
}

pub async fn run(ws: &Workspace, c: Cmd) -> Result<Report, String> {
    match c {
        Cmd::Add {
            key,
            name,
            hosts,
            feed,
            found_via,
            description,
        } => add(ws, &key, &name, &hosts, feed, found_via, description).await,
        Cmd::Feed {
            key,
            url,
            found_via,
        } => set_feed(ws, &key, &url, &found_via).await,
        Cmd::Fetch {
            key,
            url,
            file,
            since,
            until,
            dry_run,
        } => fetch(ws, &key, url, file, since, until, dry_run).await,
        Cmd::Guests(g) => match g {
            GuestCmd::Batches { key, size } => guest_batches(ws, &key, size).await,
            GuestCmd::Prompt { key, n } => guest_prompt(ws, &key, n),
            GuestCmd::Check { key } => guest_check(ws, &key).await,
            GuestCmd::Decide {
                key,
                ids,
                accept,
                reject,
                edit,
                reason,
                by,
            } => guest_decide(ws, &key, &ids, accept, reject, edit, &reason, &by).await,
            GuestCmd::Apply {
                key,
                round,
                dry_run,
            } => guest_apply(ws, &key, &round, dry_run).await,
        },
    }
}

fn check_key(key: &str) -> Result<(), String> {
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        return Err("Podcast-Schlüssel: nur Kleinbuchstaben und Ziffern".into());
    }
    Ok(())
}

async fn add(
    ws: &Workspace,
    key: &str,
    name: &str,
    hosts: &[String],
    feed: Option<String>,
    found_via: Option<String>,
    description: Option<String>,
) -> Result<Report, String> {
    check_key(key)?;
    let has_feed = feed.is_some();
    if has_feed && found_via.as_deref().is_none_or(|f| f.trim().is_empty()) {
        return Err("--feed braucht --found-via: wie wurde der Feed gefunden?".into());
    }
    let store = Store::open(ws).await?;
    if !store
        .select(&format!("SELECT VALUE id FROM podcast:`{key}`;"))
        .await?
        .is_empty()
    {
        return Ok(Report::new(
            format!("Podcast {key} gibt es schon."),
            json!({"podcast": key, "created": false}),
        ));
    }
    let known = record::people_by_slug(&store).await?;
    let position = store.select("SELECT VALUE id FROM podcast;").await?.len() + 1;
    let mut p = Map::new();
    p.insert("id".into(), json!(format!("podcast:{key}")));
    p.insert("name".into(), json!(name));
    p.insert("position".into(), json!(position));
    p.insert("feed_url".into(), json!(feed));
    if let Some(f) = &feed {
        p.insert(
            "feeds".into(),
            json!([{"url": f, "found_via": found_via.as_deref().unwrap_or("").trim()}]),
        );
    }
    p.insert("description".into(), json!(description));
    let mut stmts = vec![create("podcast", &p)];
    for h in hosts {
        let h = without_title(h);
        let pk = record::key_for(&h, &known);
        if !known.values().any(|k| *k == pk) {
            let mut person = Map::new();
            person.insert("id".into(), json!(format!("person:{pk}")));
            person.insert("name".into(), json!(h));
            stmts.push(create("person", &person));
        }
        let mut e = Map::new();
        e.insert("id".into(), json!(format!("hosts:{pk}__{key}")));
        e.insert("in".into(), json!(format!("person:{pk}")));
        e.insert("out".into(), json!(format!("podcast:{key}")));
        stmts.push(create("hosts", &e));
    }
    store.transaction(&stmts).await?;
    let (version, _) = store.export(ws).await?;
    Ok(Report::new(
        format!(
            "Podcast {name} ({key}) mit {} Host(s) angelegt. Export {version}.\nWeiter: cargo xtask podcast fetch {key}{}",
            hosts.len(),
            if has_feed { "" } else { " --url FEED" }
        ),
        json!({"podcast": key, "created": true, "next": format!("cargo xtask podcast fetch {key}")}),
    ))
}

// ------------------------------------------------------------------ RSS

#[derive(Debug, Clone)]
pub struct Episode {
    pub guid: String,
    pub date: String,
    pub title: String,
    pub url: Option<String>,
    pub description: Option<String>,
}

static ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<item\b[^>]*>(.*?)</item>").unwrap());
static NEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<atom:link[^>]*rel="next"[^>]*/?>"#).unwrap());
static HREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"href="([^"]+)""#).unwrap());
static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").unwrap());
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

fn tag(item: &str, name: &str) -> Option<String> {
    let re = Regex::new(&format!(r"(?s)<{name}\b[^>]*>(.*?)</{name}>")).ok()?;
    let raw = re.captures(item)?.get(1)?.as_str().trim();
    let raw = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw);
    Some(raw.to_string())
}

pub fn unescape(s: &str) -> String {
    let s = s
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    static NUMERIC: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"&#(x?)([0-9a-fA-F]+);").unwrap());
    let s = NUMERIC.replace_all(&s, |c: &regex::Captures| {
        let n = if &c[1] == "x" {
            u32::from_str_radix(&c[2], 16)
        } else {
            c[2].parse()
        };
        n.ok()
            .and_then(char::from_u32)
            .map(String::from)
            .unwrap_or_default()
    });
    s.replace("&amp;", "&")
}

/// Text of an HTML description: tags removed, entities decoded, whitespace collapsed.
fn plain(s: &str) -> String {
    let s = unescape(s);
    let s = s
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</p>", "\n");
    SPACE
        .replace_all(&unescape(&TAGS.replace_all(&s, " ")), " ")
        .trim()
        .to_string()
}

/// `Tue, 15 Jul 2025 16:05:35 +0000` → `2025-07-15T16:05:35Z`.
pub fn rfc2822(s: &str) -> Option<String> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    let p = if parts.first()?.ends_with(',') {
        &parts[1..]
    } else {
        &parts[..]
    };
    let day: i64 = p.first()?.parse().ok()?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| p.get(1).is_some_and(|x| x.starts_with(m)))? as i64
        + 1;
    let year: i64 = p.get(2)?.parse().ok()?;
    let hms: Vec<i64> = p
        .get(3)?
        .split(':')
        .map(|x| x.parse().unwrap_or(0))
        .collect();
    let zone = p.get(4).copied().unwrap_or("+0000");
    let offset = match zone {
        "GMT" | "UT" | "UTC" | "Z" => 0,
        z if z.len() == 5 => {
            let sign = if z.starts_with('-') { -1 } else { 1 };
            sign * (z[1..3].parse::<i64>().ok()? * 3600 + z[3..5].parse::<i64>().ok()? * 60)
        }
        _ => 0,
    };
    // Days from civil (Hinnant).
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400
        + hms.first().copied().unwrap_or(0) * 3600
        + hms.get(1).copied().unwrap_or(0) * 60
        + hms.get(2).copied().unwrap_or(0)
        - offset;
    Some(datetime(secs))
}

pub fn parse_feed(xml: &str) -> (Vec<Episode>, Option<String>) {
    let mut out = vec![];
    for c in ITEM.captures_iter(xml) {
        let item = &c[1];
        let title = tag(item, "title").map(|t| plain(&t)).unwrap_or_default();
        let url = tag(item, "link").map(|l| unescape(&l));
        let guid = tag(item, "guid")
            .map(|g| unescape(&g))
            .or_else(|| url.clone())
            .unwrap_or_else(|| title.clone());
        let Some(date) = tag(item, "pubDate").and_then(|d| rfc2822(&d)) else {
            continue;
        };
        // The first of these that is not empty (Podigee leaves <description> empty and fills content:encoded).
        let description = ["description", "content:encoded", "itunes:summary"]
            .iter()
            .filter_map(|t| tag(item, t).map(|d| plain(&d)))
            .find(|d| !d.is_empty());
        out.push(Episode {
            guid,
            date,
            title,
            url,
            description,
        });
    }
    let next = NEXT
        .find(xml)
        .and_then(|m| HREF.captures(m.as_str()))
        .map(|c| unescape(&c[1]));
    (out, next)
}

fn episode_id(podcast: &str, guid: &str) -> String {
    let h: String = Sha256::digest(guid.as_bytes())
        .iter()
        .take(12)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("episode:{podcast}_{h}")
}

async fn fetch(
    ws: &Workspace,
    key: &str,
    url: Option<String>,
    file: Option<PathBuf>,
    since: Option<String>,
    until: Option<String>,
    dry_run: bool,
) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let pod = store
        .select(&format!("SELECT * FROM podcast:`{key}`;"))
        .await?;
    let Some(pod) = pod.first() else {
        return Err(format!(
            "Podcast {key} gibt es nicht (cargo xtask podcast add)"
        ));
    };
    let mut episodes = vec![];
    let mut pages = 0;
    let mut used: Option<String> = None;
    if let Some(f) = &file {
        let xml = std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
        episodes = parse_feed(&xml).0;
        pages = 1;
    } else {
        let mut next = url
            .clone()
            .or_else(|| pod["feed_url"].as_str().map(String::from));
        if next.is_none() {
            return Err(
                "kein Feed: --url URL oder --file DATEI (oder feed_url beim Podcast)".into(),
            );
        }
        used = next.clone();
        let mut seen = BTreeSet::new();
        while let Some(u) = next.take() {
            if !seen.insert(u.clone()) || pages >= 200 {
                break;
            }
            let xml = ureq::get(&u)
                .header("User-Agent", "gaestekarte-xtask/0.1")
                .call()
                .map_err(|e| format!("{u}: {e}"))?
                .body_mut()
                .read_to_string()
                .map_err(|e| format!("{u}: {e}"))?;
            let cache = ws
                .podcasts()
                .join(key)
                .join("feed")
                .join(format!("page_{:03}.xml", pages + 1));
            write(&cache, &xml)?;
            let (eps, n) = parse_feed(&xml);
            let oldest = eps.iter().map(|e| e.date.clone()).min();
            episodes.extend(eps);
            pages += 1;
            next = n;
            // Pages are newest first; stop once we are before --since.
            if let (Some(s), Some(o)) = (&since, oldest)
                && o.as_str() < s.as_str()
            {
                break;
            }
        }
    }
    let total = episodes.len();
    episodes.retain(|e| {
        since.as_ref().is_none_or(|s| e.date.as_str() >= s.as_str())
            && until.as_ref().is_none_or(|u| e.date[..10] <= *u.as_str())
    });
    let have: BTreeSet<String> = store
        .select("SELECT VALUE guid FROM episode;")
        .await?
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let mut stmts = vec![];
    let mut added = 0;
    let mut dup = BTreeSet::new();
    for e in &episodes {
        if have.contains(&e.guid) || !dup.insert(e.guid.clone()) {
            continue;
        }
        let mut r = Map::new();
        r.insert("id".into(), json!(episode_id(key, &e.guid)));
        r.insert("podcast".into(), json!(format!("podcast:{key}")));
        r.insert("guid".into(), json!(e.guid));
        r.insert("date".into(), json!(e.date));
        r.insert("title".into(), json!(e.title));
        r.insert("url".into(), json!(e.url));
        r.insert("description".into(), json!(e.description));
        stmts.push(create("episode", &r));
        added += 1;
    }
    let msg = format!(
        "{total} Folgen im Feed ({pages} Seite(n)), {} im Zeitraum, {added} neu.",
        episodes.len()
    );
    // A fetch from the web marks the feed as checked today (and adds it to the list if it is new).
    if !dry_run && let Some(u) = &used {
        let mut feeds: Vec<Value> = pod["feeds"].as_array().cloned().unwrap_or_default();
        match feeds
            .iter_mut()
            .find(|f| f["url"].as_str() == Some(u.as_str()))
        {
            Some(f) => f["checked_at"] = json!(today()),
            None => feeds
                .push(json!({"url": u, "found_via": "podcast fetch --url", "checked_at": today()})),
        }
        stmts.push(format!(
            "UPDATE podcast:`{key}` SET feeds = {};",
            py_json(&json!(feeds))
        ));
    }
    if dry_run || stmts.is_empty() {
        return Ok(Report::new(
            format!("{msg}{}", if dry_run { " Probelauf." } else { "" }),
            json!({"in_feed": total, "in_range": episodes.len(), "added": added, "dry_run": dry_run}),
        ));
    }
    store.transaction(&stmts).await?;
    let (version, _) = store.export(ws).await?;
    append_jsonl(
        &ws.podcasts().join(key).join("log.jsonl"),
        &json!({"at": now(), "event": "fetch", "data": {"added": added, "url": used, "file": file, "since": since, "until": until}}),
    )?;
    Ok(Report::new(
        format!("{msg} Export {version}.\nWeiter: cargo xtask podcast guests batches {key}"),
        json!({"in_feed": total, "in_range": episodes.len(), "added": added, "version": version, "next": format!("cargo xtask podcast guests batches {key}")}),
    ))
}

// ------------------------------------------------------------------ guest lists

fn gdir(ws: &Workspace, key: &str) -> PathBuf {
    ws.podcasts().join(key).join("guests")
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    v.sort();
    v
}

async fn guest_batches(ws: &Workspace, key: &str, size: usize) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let dir = gdir(ws, key);
    // Episodes that already have guests, or are in a batch, are left out.
    let mut planned: BTreeSet<String> = BTreeSet::new();
    for b in files(&dir.join("batches")) {
        for r in read_jsonl(&b)? {
            planned.insert(r["guid"].as_str().unwrap_or_default().to_string());
        }
    }
    let eps = store
        .select(&format!(
            "SELECT guid, date, title, description FROM episode WHERE podcast = podcast:`{key}` AND count(<-appeared_in) = 0 ORDER BY date;"
        ))
        .await?;
    let hosts: Vec<String> = store
        .select(&format!(
            "SELECT VALUE in.name FROM hosts WHERE out = podcast:`{key}`;"
        ))
        .await?
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let todo: Vec<Value> = eps
        .into_iter()
        .filter(|e| !planned.contains(e["guid"].as_str().unwrap_or_default()))
        .map(|mut e| {
            e["date"] = json!(
                e["date"]
                    .as_str()
                    .unwrap_or("")
                    .chars()
                    .take(10)
                    .collect::<String>()
            );
            e
        })
        .collect();
    let start = files(&dir.join("batches")).len();
    let mut n = 0;
    for chunk in todo.chunks(size.max(1)) {
        n += 1;
        write_jsonl(
            &dir.join("batches")
                .join(format!("batch_{:02}.jsonl", start + n)),
            chunk,
        )?;
    }
    std::fs::create_dir_all(dir.join("results")).map_err(|e| e.to_string())?;
    write(&dir.join("hosts.txt"), &(hosts.join("\n") + "\n"))?;
    Ok(Report::new(
        format!(
            "{} Folgen ohne Gästeliste in {n} neuen Paketen.\nWeiter: cargo xtask podcast guests prompt {key} {}",
            todo.len(),
            start + 1
        ),
        json!({"episodes": todo.len(), "batches": n}),
    ))
}

fn guest_prompt(ws: &Workspace, key: &str, n: usize) -> Result<Report, String> {
    let dir = gdir(ws, key);
    let input = dir.join("batches").join(format!("batch_{n:02}.jsonl"));
    if !input.exists() {
        return Err(format!(
            "Paket {n} gibt es nicht (cargo xtask podcast guests batches {key})"
        ));
    }
    let output = dir.join("results").join(format!("batch_{n:02}.jsonl"));
    let hosts = std::fs::read_to_string(dir.join("hosts.txt")).unwrap_or_default();
    let text = format!(
        "Du stellst die Gästelisten von Podcast-Folgen zusammen.\n\n\
         - Eingabe: `{}` (JSONL: guid, date, title, description je Folge)\n\
         - Ausgabe: `{}` (JSONL, eine Zeile je Folge, in der Reihenfolge der Eingabe, nach jeder Folge anhängen; \
         hat die Datei schon Zeilen, mit der ersten fehlenden Folge weitermachen)\n\n\
         Lies nur die Eingabe und schreibe nur die Ausgabe. Keine Websuche: nur Titel und Beschreibung zählen.\n\n\
         Je Zeile: `{{\"guid\": \"…\", \"guests\": [{{\"name\": \"Vorname Nachname\", \"why\": \"woran erkannt\"}}], \"unsure\": [{{\"name\": \"…\", \"why\": \"…\"}}]}}`\n\n\
         - Gäste sind Personen, die in der Folge zu Wort kommen (Interview, Gespräch, Diskussion). Nicht: Personen, über \
         die nur gesprochen wird, Sponsoren, Redaktion, die Hosts ({}).\n\
         - Namen ohne Titel („Prof.“, „Dr.“), in der üblichen Schreibweise, vollständig (Vor- und Nachname).\n\
         - `why`: ein kurzer Beleg aus Titel oder Beschreibung („Zu Gast im Studio: …“).\n\
         - `unsure`: Namen, bei denen unklar ist, ob die Person Gast ist oder wie sie genau heißt. Sie kommen nur nach \
         einer Entscheidung in die Datenbank. Lieber einmal zu viel.\n\
         - Folgen ohne Gast (Nachrichten, Solo-Folgen): `\"guests\": []`.\n\n\
         Prüfe am Ende mit python3, dass jede Zeile gültiges JSON ist und jede guid der Eingabe genau einmal vorkommt. \
         Melde nur die Zahl der bearbeiteten Folgen.\n",
        input.display(),
        output.display(),
        hosts.lines().collect::<Vec<_>>().join(", ")
    );
    Ok(Report::new(
        text.clone(),
        json!({"prompt": text, "batch": input, "result": output}),
    ))
}

struct Name {
    id: String,
    guid: String,
    name: String,
    why: String,
    unsure: bool,
    /// Resolved key, if the name (or an alias) is known.
    known: Option<String>,
    /// Known people the name is close to (same surname), if it is not known.
    close: Vec<String>,
}

async fn guest_names(
    ws: &Workspace,
    key: &str,
    store: &Store,
) -> Result<(Vec<Name>, Vec<String>), String> {
    let dir = gdir(ws, key);
    let known = record::people_by_slug(store).await?;
    let people: BTreeMap<String, String> = store
        .select("SELECT record::id(id) AS key, name FROM person;")
        .await?
        .into_iter()
        .map(|p| {
            (
                p["key"].as_str().unwrap_or_default().to_string(),
                p["name"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let mut names = vec![];
    let mut errors = vec![];
    for b in files(&dir.join("batches")) {
        let want: Vec<String> = read_jsonl(&b)?
            .iter()
            .map(|r| r["guid"].as_str().unwrap_or_default().to_string())
            .collect();
        let rp = dir.join("results").join(b.file_name().unwrap());
        let got = if rp.exists() {
            read_jsonl(&rp)?
        } else {
            vec![]
        };
        let got_ids: BTreeSet<String> = got
            .iter()
            .map(|r| r["guid"].as_str().unwrap_or_default().to_string())
            .collect();
        let missing = want.iter().filter(|g| !got_ids.contains(*g)).count();
        if missing > 0 {
            errors.push(format!(
                "{}: {missing} Folgen fehlen",
                b.file_name().unwrap().to_string_lossy()
            ));
        }
        for r in got {
            let guid = r["guid"].as_str().unwrap_or_default().to_string();
            if !want.contains(&guid) {
                errors.push(format!("{guid}: nicht in {}", b.display()));
                continue;
            }
            for (list, unsure) in [("guests", false), ("unsure", true)] {
                for g in r[list].as_array().into_iter().flatten() {
                    let Some(name) = g["name"].as_str().map(without_title) else {
                        errors.push(format!("{guid}: Eintrag ohne name in {list}"));
                        continue;
                    };
                    let s = slug(&name);
                    let known_key = known.get(&s).cloned();
                    let surname = s.rsplit('_').next().unwrap_or("").to_string();
                    let close = if known_key.is_none() && surname.len() > 2 {
                        people
                            .iter()
                            // Same surname and same first letter of the first name: „Joschka Fischer“ is
                            // not close to „Birgit Fischer“, but „J. Fischer“ or „Joshka Fischer“ would be.
                            .filter(|(k, _)| {
                                k.rsplit('_').next() == Some(surname.as_str())
                                    && k.chars().next() == s.chars().next()
                            })
                            .map(|(k, n)| format!("{n} ({k})"))
                            .collect()
                    } else {
                        vec![]
                    };
                    names.push(Name {
                        id: format!("{}/{s}", &guid[..guid.len().min(12)]),
                        guid: guid.clone(),
                        name,
                        why: g["why"].as_str().unwrap_or("").to_string(),
                        unsure,
                        known: known_key,
                        close,
                    });
                }
            }
        }
    }
    Ok((names, errors))
}

fn flagged(n: &Name) -> Vec<String> {
    let mut f = vec![];
    if n.unsure {
        f.push(format!("unsicher: {}", n.why));
    }
    if !n.close.is_empty() {
        f.push(format!("ähnlich: {}", n.close.join(", ")));
    }
    if n.why.trim().is_empty() && !n.unsure {
        f.push("ohne Beleg".into());
    }
    f
}

fn guest_decisions(ws: &Workspace, key: &str) -> Result<BTreeMap<String, Value>, String> {
    let p = gdir(ws, key).join("decisions.jsonl");
    Ok(if p.exists() {
        read_jsonl(&p)?
            .into_iter()
            .map(|d| (d["item"].as_str().unwrap_or_default().to_string(), d))
            .collect()
    } else {
        BTreeMap::new()
    })
}

async fn guest_check(ws: &Workspace, key: &str) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let (names, errors) = guest_names(ws, key, &store).await?;
    let decided = guest_decisions(ws, key)?;
    let open: Vec<(&Name, Vec<String>)> = names
        .iter()
        .map(|n| (n, flagged(n)))
        .filter(|(n, f)| !f.is_empty() && !decided.contains_key(&n.id))
        .collect();
    let new: BTreeSet<&str> = names
        .iter()
        .filter(|n| n.known.is_none() && !n.unsure)
        .map(|n| n.name.as_str())
        .collect();
    let mut text = format!(
        "{} Namen, davon {} bekannt, {} neue Personen, {} offen zur Entscheidung.",
        names.len(),
        names.iter().filter(|n| n.known.is_some()).count(),
        new.len(),
        open.len()
    );
    for e in errors.iter().take(40) {
        text.push_str(&format!("\n  X {e}"));
    }
    for (n, f) in open.iter().take(200) {
        text.push_str(&format!("\n  {}  {}  [{}]", n.id, n.name, f.join("; ")));
    }
    if errors.is_empty() {
        text.push_str(&if open.is_empty() {
            format!("\nWeiter: cargo xtask podcast guests apply {key} --round NAME")
        } else {
            format!("\nWeiter: cargo xtask podcast guests decide {key} ID --accept|--reject|--edit NAME --reason \"…\"")
        });
    }
    Ok(Report::new(
        text,
        json!({"names": names.len(), "new_people": new.len(), "errors": errors, "open": open.iter().map(|(n, f)| json!({"id": n.id, "name": n.name, "guid": n.guid, "flags": f})).collect::<Vec<_>>()}),
    ))
}

#[allow(clippy::too_many_arguments)]
async fn guest_decide(
    ws: &Workspace,
    key: &str,
    ids: &[String],
    accept: bool,
    reject: bool,
    edit: Option<String>,
    reason: &str,
    by: &str,
) -> Result<Report, String> {
    if reason.trim().len() < 3 {
        return Err("--reason: jede Entscheidung braucht eine Begründung".into());
    }
    let store = Store::open(ws).await?;
    let (names, _) = guest_names(ws, key, &store).await?;
    let known: BTreeSet<&str> = names.iter().map(|n| n.id.as_str()).collect();
    for id in ids {
        if !known.contains(id.as_str()) {
            return Err(format!(
                "{id}: unbekannt (cargo xtask podcast guests check {key})"
            ));
        }
    }
    let action = if accept {
        "accept"
    } else if reject {
        "reject"
    } else if edit.is_some() {
        "edit"
    } else {
        return Err("--accept, --reject oder --edit NAME".into());
    };
    for id in ids {
        let mut d =
            json!({"item": id, "action": action, "reason": reason.trim(), "by": by, "at": now()});
        if let Some(v) = &edit {
            d["value"] = json!(v);
        }
        append_jsonl(&gdir(ws, key).join("decisions.jsonl"), &d)?;
    }
    Ok(Report::new(
        format!("{} Entscheidung(en): {action}.", ids.len()),
        json!({"decided": ids}),
    ))
}

async fn guest_apply(
    ws: &Workspace,
    key: &str,
    round: &str,
    dry_run: bool,
) -> Result<Report, String> {
    if round.is_empty()
        || !round
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        return Err("--round: nur Kleinbuchstaben und Ziffern, z. B. g1".into());
    }
    let store = Store::open(ws).await?;
    if !store
        .select(&format!("SELECT VALUE id FROM round:`{round}`;"))
        .await?
        .is_empty()
    {
        return Err(format!("Runde {round} gibt es schon"));
    }
    let (names, errors) = guest_names(ws, key, &store).await?;
    if !errors.is_empty() {
        return Err(format!(
            "Ergebnisse unvollständig: cargo xtask podcast guests check {key}"
        ));
    }
    let decided = guest_decisions(ws, key)?;
    let mut known = record::people_by_slug(&store).await?;
    let hosts: BTreeSet<String> = store
        .select(&format!(
            "SELECT VALUE record::id(in) FROM hosts WHERE out = podcast:`{key}`;"
        ))
        .await?
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let eps: BTreeMap<String, String> = store
        .select(&format!(
            "SELECT guid, <string> id AS id FROM episode WHERE podcast = podcast:`{key}`;"
        ))
        .await?
        .into_iter()
        .map(|e| {
            (
                e["guid"].as_str().unwrap_or_default().to_string(),
                e["id"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let edges: BTreeSet<(String, String)> = store
        .select("SELECT <string> in AS a, <string> out AS b FROM appeared_in;")
        .await?
        .into_iter()
        .map(|e| {
            (
                e["a"]
                    .as_str()
                    .unwrap_or_default()
                    .replace(['`', '⟨', '⟩'], ""),
                e["b"]
                    .as_str()
                    .unwrap_or_default()
                    .replace(['`', '⟨', '⟩'], ""),
            )
        })
        .collect();
    let at = timestamp_now();
    let mut stmts = vec![];
    let mut pending = vec![];
    let (mut new_people, mut appearances, mut rejected) = (0, 0, 0);
    let mut seen_edges = BTreeSet::new();
    let mut decisions = vec![];
    for n in &names {
        let f = flagged(n);
        let d = decided.get(&n.id);
        if !f.is_empty() && d.is_none() {
            pending.push(n.id.clone());
            continue;
        }
        let (action, by, reason) = match d {
            Some(d) => (
                d["action"].as_str().unwrap_or("").to_string(),
                d["by"].as_str().unwrap_or("human").to_string(),
                d["reason"].as_str().unwrap_or("").to_string(),
            ),
            None => ("accept".into(), "worker".into(), n.why.clone()),
        };
        if action == "reject" {
            rejected += 1;
        }
        let name = match (action.as_str(), d.and_then(|d| d["value"].as_str())) {
            ("edit", Some(v)) => without_title(v),
            _ => n.name.clone(),
        };
        let pk = known
            .get(&slug(&name))
            .cloned()
            .or_else(|| known.get(&name).cloned());
        if action != "reject" {
            let pk = match pk {
                Some(k) => k,
                None => {
                    let k = slug(&name);
                    let mut p = Map::new();
                    p.insert("id".into(), json!(format!("person:{k}")));
                    p.insert("name".into(), json!(name));
                    stmts.push(create("person", &p));
                    known.insert(k.clone(), k.clone());
                    new_people += 1;
                    k
                }
            };
            let Some(eid) = eps.get(&n.guid) else {
                continue;
            };
            let eid_plain = eid.replace(['`', '⟨', '⟩'], "");
            if !hosts.contains(&pk)
                && !edges.contains(&(format!("person:{pk}"), eid_plain.clone()))
                && seen_edges.insert((pk.clone(), eid_plain.clone()))
            {
                let mut e = Map::new();
                let ekey = crate::export::key_of(&eid_plain).to_string();
                e.insert("id".into(), json!(format!("appeared_in:{pk}__{ekey}")));
                e.insert("in".into(), json!(format!("person:{pk}")));
                e.insert("out".into(), json!(eid_plain));
                stmts.push(create("appeared_in", &e));
                appearances += 1;
            }
            let mut row = Map::new();
            row.insert("person".into(), json!(format!("person:{pk}")));
            row.insert("action".into(), json!(action));
            row.insert("by".into(), json!(by));
            row.insert("reason".into(), json!(format!("{} ({})", reason, n.guid)));
            row.insert("flags".into(), json!(f));
            decisions.push((pk, row));
        }
    }
    if !pending.is_empty() {
        return Err(format!(
            "{} Namen noch nicht entschieden: cargo xtask podcast guests check {key}",
            pending.len()
        ));
    }
    let mut rr = Map::new();
    rr.insert("id".into(), json!(format!("round:{round}")));
    rr.insert("kind".into(), json!("import"));
    rr.insert(
        "goal".into(),
        json!(format!(
            "Gästelisten von {key} aus Titel und Beschreibung der Folgen"
        )),
    );
    rr.insert("method".into(), json!(ws.show(&gdir(ws, key))));
    rr.insert("applied_at".into(), json!(at));
    rr.insert("people".into(), json!(new_people));
    stmts.insert(0, create("round", &rr));
    let mut counter: BTreeMap<String, usize> = BTreeMap::new();
    for (pk, mut row) in decisions {
        let n = counter.entry(pk.clone()).or_default();
        *n += 1;
        row.insert(
            "id".into(),
            json!(format!("decision:{round}__{pk}__appeared_in__{n}")),
        );
        row.insert("round".into(), json!(format!("round:{round}")));
        row.insert("field".into(), json!("appeared_in"));
        row.insert("decided_at".into(), json!(at));
        stmts.push(create("decision", &row));
    }
    let msg =
        format!("{new_people} neue Personen, {appearances} Auftritte, {rejected} Namen verworfen.");
    if dry_run {
        return Ok(Report::new(
            format!("Probelauf: {msg}"),
            json!({"new_people": new_people, "appearances": appearances, "rejected": rejected, "dry_run": true}),
        ));
    }
    store.transaction(&stmts).await?;
    let (version, _) = store.export(ws).await?;
    append_jsonl(
        &gdir(ws, key).join("log.jsonl"),
        &json!({"at": now(), "event": "apply", "data": {"round": round, "new_people": new_people, "appearances": appearances}}),
    )?;
    Ok(Report::new(
        format!(
            "{msg} Export {version}.\nWeiter: neue Gäste recherchieren (cargo xtask status zeigt den Befehl)"
        ),
        json!({"new_people": new_people, "appearances": appearances, "rejected": rejected, "version": version}),
    ))
}

fn timestamp_now() -> String {
    format!("{}T00:00:00Z", today())
}

#[allow(dead_code)]
fn show(v: &Value) -> String {
    py_json(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(
            rfc2822("Tue, 15 Jul 2025 16:05:35 +0000").unwrap(),
            "2025-07-15T16:05:35Z"
        );
        assert_eq!(
            rfc2822("Fri, 11 Dec 2026 16:07:33 +0100").unwrap(),
            "2026-12-11T15:07:33Z"
        );
    }

    #[test]
    fn feed() {
        let xml = r#"<rss><channel><atom:link href="https://x/feed?page=2" rel="next"/><item><title>#1 &amp; mehr</title><guid>abc</guid>
            <pubDate>Tue, 15 Jul 2025 16:05:35 +0000</pubDate><description><![CDATA[<p>Zu Gast: <b>A B</b></p>]]></description></item></channel></rss>"#;
        let (e, next) = parse_feed(xml);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].title, "#1 & mehr");
        assert_eq!(e[0].description.as_deref(), Some("Zu Gast: A B"));
        assert_eq!(next.as_deref(), Some("https://x/feed?page=2"));
    }
}

async fn set_feed(ws: &Workspace, key: &str, url: &str, found_via: &str) -> Result<Report, String> {
    if found_via.trim().is_empty() {
        return Err("--found-via: wie wurde der Feed gefunden?".into());
    }
    let store = Store::open(ws).await?;
    let pod = store
        .select(&format!("SELECT * FROM podcast:`{key}`;"))
        .await?;
    let Some(pod) = pod.first() else {
        return Err(format!(
            "Podcast {key} gibt es nicht (cargo xtask podcast add)"
        ));
    };
    let mut feeds: Vec<Value> = pod["feeds"].as_array().cloned().unwrap_or_default();
    match feeds.iter_mut().find(|f| f["url"].as_str() == Some(url)) {
        Some(f) => f["found_via"] = json!(found_via.trim()),
        None => feeds.push(json!({"url": url, "found_via": found_via.trim()})),
    }
    store
        .transaction(&[format!(
            "UPDATE podcast:`{key}` SET feed_url = {}, feeds = {};",
            py_json(&json!(url)),
            py_json(&json!(feeds))
        )])
        .await?;
    let (version, _) = store.export(ws).await?;
    append_jsonl(
        &ws.podcasts().join(key).join("log.jsonl"),
        &json!({"at": now(), "event": "feed", "data": {"url": url, "found_via": found_via}}),
    )?;
    Ok(Report::new(
        format!(
            "Feed für {key}: {url} ({found_via}). Export {version}.\nWeiter: cargo xtask podcast fetch {key} --dry-run"
        ),
        json!({"podcast": key, "feed_url": url, "feeds": feeds, "next": format!("cargo xtask podcast fetch {key} --dry-run")}),
    ))
}
