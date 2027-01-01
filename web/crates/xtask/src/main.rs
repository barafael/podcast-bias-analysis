//! `cargo xtask`: the one tool for the guest map's data, for people and agents alike.
//!
//! Every command loads the workspace's text export into an in-memory SurrealDB, works there and,
//! if it changed something, writes the export back. Start with `cargo xtask status`: it says where
//! things stand and which command comes next. `--json` gives machine-readable output everywhere.

mod export;
mod history;
mod podcast;
mod record;
mod round;
mod rules;
mod store;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde_json::{Value, json};

use store::{Store, Workspace};

#[derive(Parser)]
#[command(
    name = "cargo xtask",
    version,
    about = "Die Gästekarte bearbeiten: Podcasts, Gäste, Runden mit Begründungen, Export.",
    long_about = "Die Gästekarte bearbeiten: Podcasts, Gäste, Runden mit Begründungen, Export.\n\n\
        Anfangen mit `cargo xtask status`: zeigt den Stand und den nächsten Befehl.\n\
        Eine Runde: round new → round batches → round prompt N (je Bearbeiter) → round check → round review\n\
        → round decide → round build → round apply → publish.\n\
        Alle Befehle: --json für maschinenlesbare Ausgabe; sicher wiederholbar; keine Rückfragen."
)]
struct Cli {
    /// The workspace (folder with workspace.toml). Default: the nearest one upwards.
    #[arg(long, global = true)]
    workspace: Option<PathBuf>,
    /// Machine-readable output: one JSON object on stdout.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Where the data and every round stand, and the next command for each.
    Status,
    /// A new, empty workspace (e.g. for a test run in isolation).
    Init {
        dir: PathBuf,
        /// Start from this workspace's schema and methods.
        #[arg(long)]
        from: Option<PathBuf>,
        /// Also copy its data (the export), to try changes on a copy of the real data.
        #[arg(long)]
        with_data: bool,
    },
    /// Run SurrealQL against the loaded data (changes are discarded unless --write).
    Query {
        sql: String,
        /// Keep changes and write the export. Prefer the round commands: they record why.
        #[arg(long)]
        write: bool,
    },
    /// Write the export again, or with --check only compare.
    Export {
        #[arg(long)]
        check: bool,
    },
    /// Check the export, run the website's checker, show what changed in git. Commits nothing.
    Publish,
    /// The mechanical rules a round can use.
    Rules,
    /// Rounds: research, rescoring, text changes. Every change goes through a decision with a reason.
    #[command(subcommand)]
    Round(RoundCmd),
    /// Podcasts, episodes and guest lists.
    #[command(subcommand)]
    Podcast(podcast::Cmd),
    /// Record rounds r1… that were run before xtask, as `round` records (once).
    MigrateRounds {
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum RoundCmd {
    /// All rounds of the workspace and their step.
    List,
    /// Start a round: select people, freeze their current standings, copy the method.
    New {
        kind: round::Kind,
        /// Lower-case letters and digits, e.g. r12.
        name: String,
        /// What the round is for, in one sentence (goes into the instructions and the database).
        #[arg(long)]
        goal: String,
        /// SurrealQL returning person keys, e.g.
        /// "SELECT VALUE record::id(id) FROM person WHERE fn::current_standing(id).evidence CONTAINS 'lr '".
        #[arg(long)]
        select: Option<String>,
        /// People by name (repeatable); for research also people not yet in the database.
        #[arg(long = "person")]
        people: Vec<String>,
        /// A file with one name per line.
        #[arg(long)]
        people_file: Option<PathBuf>,
        /// Mechanical rules, applied before agents see the texts (cargo xtask rules).
        #[arg(long = "rule")]
        rules: Vec<String>,
        #[arg(long, default_value_t = 40)]
        batch_size: usize,
        /// Date of the new standings (YYYY-MM-DD); default: the day of `round apply`.
        #[arg(long)]
        date: Option<String>,
        /// Instructions to copy in; default: the workspace's method for this kind.
        #[arg(long)]
        method: Option<PathBuf>,
        /// Extra instructions for this round only, placed before the method (e.g. how deep to research).
        #[arg(long)]
        extra: Option<PathBuf>,
        /// Only these fields may change, comma-separated (e.g. identity,affiliation for an offices update).
        #[arg(long, value_delimiter = ',')]
        fields: Vec<String>,
        /// `round check` warns about results with fewer sources (research).
        #[arg(long)]
        min_sources: Option<usize>,
    },
    /// Write the batches the agents work on.
    Batches {
        name: String,
        #[arg(long)]
        force: bool,
    },
    /// The complete prompt for the agent of batch N (print and pass it on).
    Prompt {
        name: String,
        /// Batch number; with --write all batches.
        n: Option<usize>,
        /// Write the prompts to rounds/NAME/prompts/batch_NN.md and print their paths: an agent
        /// then only needs "read this file and do what it says".
        #[arg(long)]
        write: bool,
    },
    /// Old against new values of the people who had a standing: per person and per axis.
    Compare { name: String },
    /// After a conflict at apply: take the current standings as the new base. Changes of the
    /// people whose standing changed are flagged, so someone looks at them again.
    Rebase { name: String },
    /// Are the results complete and well-formed?
    Check { name: String },
    /// Sort the changes: accepted with the agent's reason, or flagged for a decision (review.md).
    Review { name: String },
    /// The flagged changes that still need a decision.
    Pending { name: String },
    /// Decide flagged changes. IDs from `round pending`; `all-pending` for all open ones.
    Decide {
        name: String,
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long, group = "act")]
        accept: bool,
        #[arg(long, group = "act")]
        reject: bool,
        /// Replace with this value (JSON, or plain text for text fields).
        #[arg(long, group = "act")]
        edit: Option<String>,
        /// Why. Required.
        #[arg(long)]
        reason: String,
        /// Who decided: human (default) or agent.
        #[arg(long, default_value = "human")]
        by: String,
    },
    /// Compute the new standings from base, rules, results and decisions (build.jsonl).
    Build { name: String },
    /// Write the round into the data: standings, the round record, all decisions; then export.
    Apply {
        name: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// Close a round without applying it, e.g. when its method turned out to be flawed. The files stay.
    Drop {
        name: String,
        #[arg(long)]
        reason: String,
    },
}

/// What a command reports: text for people, the same as JSON for agents.
pub struct Report {
    pub text: String,
    pub data: Value,
}

impl Report {
    pub fn new(text: impl Into<String>, data: Value) -> Self {
        Report {
            text: text.into(),
            data,
        }
    }
}

async fn run(cli: Cli) -> Result<Report, String> {
    if let Cmd::Init {
        dir,
        from,
        with_data,
    } = &cli.cmd
    {
        return init(dir, from.as_deref(), *with_data).await;
    }
    let ws = Workspace::find(cli.workspace.as_deref())?;
    match cli.cmd {
        Cmd::Init { .. } => unreachable!(),
        Cmd::Status => status(&ws).await,
        Cmd::Query { sql, write } => {
            let store = Store::open(&ws).await?;
            let out = store.query(&sql).await?;
            let mut text = serde_json::to_string_pretty(&out).unwrap();
            if write {
                let (version, _) = store.export(&ws).await?;
                text.push_str(&format!("\nExport geschrieben (Version {version})."));
            }
            Ok(Report::new(text, json!({"results": out})))
        }
        Cmd::Export { check } => {
            let store = Store::open(&ws).await?;
            if check {
                let stale = store.stale(&ws).await?;
                if stale.is_empty() {
                    return Ok(Report::new("Export ist aktuell.", json!({"stale": []})));
                }
                return Err(format!(
                    "Export weicht ab: {} (cargo xtask export)",
                    stale.join(", ")
                ));
            }
            let (version, counts) = store.export(&ws).await?;
            let list: Vec<_> = counts.iter().map(|(t, n)| format!("{t} {n}")).collect();
            Ok(Report::new(
                format!(
                    "Version {version} -> {}\n{}",
                    ws.show(&ws.data()),
                    list.join(", ")
                ),
                json!({"version": version, "records": counts.into_iter().map(|(t, n)| (t, json!(n))).collect::<serde_json::Map<_, _>>()}),
            ))
        }
        Cmd::Publish => publish(&ws).await,
        Cmd::Rules => {
            let text = rules::RULES
                .iter()
                .map(|r| {
                    format!(
                        "{:<12} {}{}",
                        r.name,
                        r.about,
                        if r.view_only { " (nur Ansicht)" } else { "" }
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            Ok(Report::new(
                text,
                json!(
                    rules::RULES
                        .iter()
                        .map(
                            |r| json!({"name": r.name, "about": r.about, "view_only": r.view_only})
                        )
                        .collect::<Vec<_>>()
                ),
            ))
        }
        Cmd::Round(c) => round_cmd(&ws, c).await,
        Cmd::Podcast(c) => podcast::run(&ws, c).await,
        Cmd::MigrateRounds { dry_run } => history::migrate(&ws, dry_run).await,
    }
}

async fn round_cmd(ws: &Workspace, c: RoundCmd) -> Result<Report, String> {
    match c {
        RoundCmd::List => {
            let store = Store::open(ws).await?;
            let applied = applied_rounds(&store).await?;
            let mut rows = vec![];
            for name in round::all(ws) {
                let r = round::Round::open(ws, &name)?;
                rows.push(round::state(ws, &r, &applied).await?);
            }
            let text = if rows.is_empty() {
                format!("Keine Runden in {}.", ws.show(&ws.rounds()))
            } else {
                rows.iter()
                    .map(|s| format!("{:<8} {:<8} {:<40} → {}", s.name, s.kind, s.step, s.next))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            Ok(Report::new(text, json!(rows)))
        }
        RoundCmd::New {
            kind,
            name,
            goal,
            select,
            mut people,
            people_file,
            rules,
            batch_size,
            date,
            method,
            extra,
            fields,
            min_sources,
        } => {
            if let Some(f) = people_file {
                let t = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                people.extend(
                    t.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(String::from),
                );
            }
            round::new(
                ws,
                round::NewArgs {
                    kind,
                    name,
                    goal,
                    select,
                    people,
                    rules,
                    batch_size,
                    date,
                    method,
                    extra,
                    fields,
                    min_sources,
                },
            )
            .await
        }
        RoundCmd::Batches { name, force } => round::batches(ws, &name, force).await,
        RoundCmd::Prompt { name, n, write } => match (n, write) {
            (_, true) => round::write_prompts(ws, &name),
            (Some(n), false) => round::prompt(ws, &name, n),
            (None, false) => Err("Paketnummer N oder --write".into()),
        },
        RoundCmd::Compare { name } => round::compare(ws, &name),
        RoundCmd::Rebase { name } => round::rebase(ws, &name).await,
        RoundCmd::Check { name } => round::check(ws, &name),
        RoundCmd::Review { name } => round::review(ws, &name),
        RoundCmd::Pending { name } => round::pending(ws, &name),
        RoundCmd::Decide {
            name,
            ids,
            accept,
            reject,
            edit,
            reason,
            by,
        } => {
            let action = match (accept, reject, edit) {
                (true, _, _) => round::Action::Accept,
                (_, true, _) => round::Action::Reject,
                (_, _, Some(v)) => {
                    round::Action::Edit(serde_json::from_str(&v).unwrap_or(Value::String(v)))
                }
                _ => return Err("--accept, --reject oder --edit WERT".into()),
            };
            round::decide(ws, &name, &ids, action, &reason, &by)
        }
        RoundCmd::Build { name } => round::build(ws, &name),
        RoundCmd::Apply { name, dry_run } => round::apply(ws, &name, dry_run).await,
        RoundCmd::Drop { name, reason } => round::drop_round(ws, &name, &reason),
    }
}

async fn applied_rounds(store: &Store) -> Result<std::collections::BTreeSet<String>, String> {
    let mut s: std::collections::BTreeSet<String> = store
        .select("SELECT VALUE round FROM standing GROUP BY round;")
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    if let Ok(v) = store
        .select("SELECT VALUE record::id(id) FROM round;")
        .await
    {
        s.extend(v.into_iter().filter_map(|v| v.as_str().map(String::from)));
    }
    Ok(s)
}

async fn status(ws: &Workspace) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let one = |v: Vec<Value>| {
        v.first()
            .and_then(|x| x.get("n"))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    };
    let people = one(store
        .select("SELECT count() AS n FROM person GROUP ALL;")
        .await?);
    let rated = one(store
        .select("SELECT count() AS n FROM person WHERE fn::current_standing(id) != NONE GROUP ALL;")
        .await?);
    let unrated: Vec<String> = store
        .select("SELECT VALUE name FROM person WHERE fn::current_standing(id) = NONE AND count(->appeared_in) > 0 ORDER BY name;")
        .await?
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let podcasts = store.select("SELECT record::id(id) AS key, name, count(<-hosts) AS hosts, feed_url, (SELECT count() AS n FROM episode WHERE podcast = $parent.id GROUP ALL)[0].n AS episodes FROM podcast ORDER BY position;").await?;
    let applied = applied_rounds(&store).await?;
    let mut rounds = vec![];
    for name in round::all(ws) {
        let r = round::Round::open(ws, &name)?;
        rounds.push(round::state(ws, &r, &applied).await?);
    }
    let stale = store.stale(ws).await?;
    let mut text = format!("Arbeitsbereich {}\n", ws.root.display());
    text.push_str(&format!(
        "Personen {people}, eingeordnet {rated}, Gäste ohne Einordnung {}\n",
        unrated.len()
    ));
    for p in &podcasts {
        text.push_str(&format!(
            "  Podcast {} ({}): {} Folgen{}\n",
            p["name"].as_str().unwrap_or(""),
            p["key"].as_str().unwrap_or(""),
            p["episodes"].as_u64().unwrap_or(0),
            if p["feed_url"].is_string() {
                String::new()
            } else {
                format!(
                    ", kein Feed (cargo xtask podcast feed {} --url URL --found-via \"…\")",
                    p["key"].as_str().unwrap_or("")
                )
            }
        ));
    }
    if !stale.is_empty() {
        text.push_str(&format!(
            "Export weicht ab ({}): cargo xtask export\n",
            stale.join(", ")
        ));
    }
    let open: Vec<&round::State> = rounds
        .iter()
        .filter(|s| s.step != "eingespielt" && !s.step.starts_with("verworfen"))
        .collect();
    if open.is_empty() {
        text.push_str("Keine offene Runde.");
        if !unrated.is_empty() {
            text.push_str("\nVorschlag: cargo xtask round new research rNN --goal \"Neue Gäste einordnen\" --select \"SELECT VALUE record::id(id) FROM person WHERE fn::current_standing(id) = NONE AND count(->appeared_in) > 0\"");
        }
    } else {
        for s in &open {
            text.push_str(&format!(
                "Runde {} ({}): {}\n  Weiter: {}\n",
                s.name, s.kind, s.step, s.next
            ));
        }
    }
    Ok(Report::new(
        text.trim_end(),
        json!({"workspace": ws.root, "people": people, "rated": rated, "unrated_guests": unrated, "podcasts": podcasts, "rounds": rounds, "export_stale": stale}),
    ))
}

async fn init(
    dir: &std::path::Path,
    from: Option<&std::path::Path>,
    with_data: bool,
) -> Result<Report, String> {
    if dir.join("workspace.toml").exists() {
        return Err(format!("{} ist schon ein Arbeitsbereich", dir.display()));
    }
    std::fs::create_dir_all(dir.join("rounds")).map_err(|e| e.to_string())?;
    let mut toml = String::from(
        "# Arbeitsbereich für cargo xtask. Pfade relativ zu dieser Datei.\ndata = \"data\"\nschema = \"schema.surql\"\nrounds = \"rounds\"\n",
    );
    match from {
        Some(src) => {
            let ws = Workspace::find(Some(src))?;
            std::fs::copy(ws.schema(), dir.join("schema.surql")).map_err(|e| e.to_string())?;
            if with_data {
                for entry in ["manifest.json", "schema.surql"]
                    .into_iter()
                    .map(String::from)
                    .chain(
                        std::fs::read_dir(ws.data().join("data"))
                            .map_err(|e| e.to_string())?
                            .flatten()
                            .map(|e| format!("data/{}", e.file_name().to_string_lossy())),
                    )
                {
                    let to = dir.join("data").join(&entry);
                    std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
                    std::fs::copy(ws.data().join(&entry), &to)
                        .map_err(|e| format!("{entry}: {e}"))?;
                }
            }
            if !ws.layout.methods.is_empty() {
                std::fs::create_dir_all(dir.join("methods")).map_err(|e| e.to_string())?;
                toml.push_str("\n[methods]\n");
                for (kind, p) in &ws.layout.methods {
                    let name = p.file_name().unwrap().to_string_lossy().to_string();
                    std::fs::copy(ws.root.join(p), dir.join("methods").join(&name))
                        .map_err(|e| e.to_string())?;
                    toml.push_str(&format!("{kind} = \"methods/{name}\"\n"));
                }
            }
        }
        None => return Err("--from WORKSPACE: woher Schema und Anleitungen kommen".into()),
    }
    store::write(&dir.join("workspace.toml"), &toml)?;
    // An empty export, so the workspace is consistent from the start.
    let ws = Workspace::find(Some(dir))?;
    Store::open(&ws).await?.export(&ws).await?;
    Ok(Report::new(
        format!(
            "Arbeitsbereich {} angelegt, {}.\nWeiter: cargo xtask --workspace {} status",
            dir.display(),
            if with_data {
                "mit einer Kopie der Daten"
            } else {
                "ohne Daten"
            },
            dir.display()
        ),
        json!({"workspace": dir}),
    ))
}

async fn publish(ws: &Workspace) -> Result<Report, String> {
    let store = Store::open(ws).await?;
    let stale = store.stale(ws).await?;
    if !stale.is_empty() {
        return Err(format!(
            "Export weicht ab ({}): erst cargo xtask export",
            stale.join(", ")
        ));
    }
    let web = ws.root.join("web");
    let mut text = String::from("Export ist aktuell.\n");
    let mut checked = false;
    if web.join("Cargo.toml").exists() {
        let out = std::process::Command::new("cargo")
            .args(["run", "-q", "-p", "rzcheck", "--profile", "xtask", "--"])
            .arg(ws.data())
            .current_dir(&web)
            .output()
            .map_err(|e| format!("rzcheck: {e}"))?;
        let log = String::from_utf8_lossy(&out.stdout).to_string()
            + &String::from_utf8_lossy(&out.stderr);
        if !out.status.success() {
            return Err(format!(
                "rzcheck schlug fehl:\n{}",
                log.lines()
                    .rev()
                    .take(15)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
        checked = true;
        text.push_str(&format!(
            "rzcheck: {}\n",
            log.lines().last().unwrap_or("ok")
        ));
    }
    let git = std::process::Command::new("git")
        .args(["status", "--short"])
        .current_dir(&ws.root)
        .output();
    let changes = git
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    text.push_str(if changes.trim().is_empty() {
        "git: nichts zu committen."
    } else {
        "git:\n"
    });
    text.push_str(changes.trim_end());
    if !changes.trim().is_empty() {
        text.push_str(
            "\nCommit und Push bleiben bei dir (ein Push auf main veröffentlicht die Seite).",
        );
    }
    Ok(Report::new(
        text,
        json!({"export": "current", "rzcheck": checked, "git_status": changes}),
    ))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let as_json = cli.json;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    match rt.block_on(run(cli)) {
        Ok(r) => {
            if as_json {
                println!("{}", json!({"ok": true, "data": r.data, "text": r.text}));
            } else {
                println!("{}", r.text);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if as_json {
                println!("{}", json!({"ok": false, "error": e}));
            } else {
                eprintln!("Fehler: {e}");
            }
            ExitCode::FAILURE
        }
    }
}
