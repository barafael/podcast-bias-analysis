//! A person and everything attached to them: current standing with evidence, positions,
//! publications, podcasts, appearances and earlier standings. Used beside the maps and on the page
//! of a person.

use leptos::prelude::*;
use rzcore::Manifest;
use rzcore::queries;

use crate::data::{
    Appearance, Audit, Person, Publication, Stance, Standing, axis, axis_pill, axis_word,
    conf_label, german_date, item_label, signed, topic_label,
};
use crate::kb::{Kb, Live};
use crate::loading::LoadSteps;
use crate::router::{Route, href};

fn axis_row(
    label: &'static str,
    low: &'static str,
    high: &'static str,
    axis: &'static str,
    v: Option<f64>,
) -> AnyView {
    match v {
        Some(v) => {
            let pct = ((v + 2.0) / 4.0 * 100.0).clamp(0.0, 100.0);
            view! {
                <div class="axis-row">
                    <div class="axis-top">
                        <span class="axis-label">{label}</span>
                        <span class="axis-value">
                            <b>{signed(v)}</b>
                            <span>{axis_word(axis, v)}</span>
                        </span>
                    </div>
                    <div class="axis-track">
                        <span class="axis-tick" style="left:0%"></span>
                        <span class="axis-tick" style="left:25%"></span>
                        <span class="axis-zero"></span>
                        <span class="axis-tick" style="left:75%"></span>
                        <span class="axis-tick" style="left:100%"></span>
                        <span class="axis-dot" style=format!("left:{pct:.1}%")></span>
                    </div>
                    <div class="axis-poles">
                        <span>{low}</span>
                        <span>{high}</span>
                    </div>
                </div>
            }
            .into_any()
        }
        None => view! {
            <div class="axis-row missing">
                <div class="axis-top">
                    <span class="axis-label">{label}</span>
                    <span class="axis-value">
                        <b>"—"</b>
                        // Most people were never assessed on this axis.
                        <span>{if crate::data::axis(axis).optional { "nicht erfasst" } else { "nicht belegbar" }}</span>
                    </span>
                </div>
                <div class="axis-track empty"></div>
            </div>
        }
        .into_any(),
    }
}

fn short_source_label(url: &str) -> String {
    let stripped = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/');
    let (host, rest) = stripped.split_once('/').unwrap_or((stripped, ""));
    if rest.is_empty() {
        return host.to_string();
    }
    let clean_rest: String = rest.chars().take(38).collect();
    if rest.chars().count() > 38 {
        format!("{host}/{clean_rest}…")
    } else {
        format!("{host}/{clean_rest}")
    }
}

fn is_link(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn external(url: String, label: String) -> impl IntoView {
    view! { <a href=url.clone() title=url target="_blank" rel="noopener noreferrer">{label}</a> }
}

/// The current standing: badges and axes.
fn standing_view(s: &Standing) -> impl IntoView + use<> {
    let conf = conf_label(s.confidence.as_deref());
    let status = if s.status == "n.e." {
        "nicht eingeordnet".to_string()
    } else {
        s.status.clone()
    };
    view! {
        <div class="badges">
            <span class=format!("badge status-{}", s.status.replace('.', ""))>{status}</span>
            <span class=format!("badge conf-{conf}")>
                <span class=format!("dot dot-{conf}")></span>
                {format!("Konfidenz: {conf}")}
            </span>
        </div>
        <div class="axes">
            {axis_row("Taube ↔ Falke", "Taube (−2)", "Falke (+2)", "hd", s.hd)}
            {axis_row("Liberal ↔ Autoritär", "liberal (−2)", "autoritär (+2)", "la", s.la)}
            {axis_row("Kollektiv ↔ Individualistisch", "kollektiv (−2)", "individualistisch (+2)", "ki", s.ki)}
            {axis_row("Israel / Palästina", "pro-palästinensisch (−2)", "pro-israelisch (+2)", "ip", s.ip)}
            {axis_row("Ukraine / Russland", "russlandnah (−2)", "pro-ukrainisch (+2)", "ur", s.ur)}
        </div>
    }
}

fn stance_item(st: Stance) -> impl IntoView {
    let badge = st
        .axis
        .as_deref()
        .zip(st.value)
        .map(|(a, v)| axis_pill(a, v));
    view! {
        <li class="stance-item">
            <div class="stance-meta">
                <span class="topic-tag">{st.item.as_deref().map(item_label).unwrap_or_else(|| topic_label(&st.topic))}</span>
                {badge.map(|b| view! { <span class="ax-pill">{b}</span> })}
                {st.date.map(|d| view! { <span class="stance-date">{d}</span> })}
                {st.source.filter(|u| is_link(u)).map(|u| view! {
                    <a class="stance-src" href=u target="_blank" rel="noopener noreferrer">"Quelle ↗"</a>
                })}
            </div>
            <p class="stance-pos">{st.position}</p>
            {st.quote.map(|q| view! { <blockquote class="stance-quote">{format!("„{q}“")}</blockquote> })}
        </li>
    }
}

fn publication_item(p: Publication) -> impl IntoView {
    let kind = match p.kind.as_str() {
        "artikel" => Some("Artikel"),
        "film" => Some("Film/Doku"),
        "sonstiges" => Some("Studie/Audio"),
        _ => None,
    };
    let details: Vec<String> = [
        kind.map(String::from),
        p.publisher,
        p.year.map(|y| y.to_string()),
    ]
    .into_iter()
    .flatten()
    .collect();
    let title = match p.url.filter(|u| is_link(u)) {
        Some(u) => external(u, p.title).into_any(),
        None => p.title.into_any(),
    };
    view! {
        <li>
            <cite>{title}</cite>
            {(!details.is_empty()).then(|| view! { <span class="muted">{format!(" — {}", details.join(", "))}</span> })}
        </li>
    }
}

/// Appearances grouped by podcast, in the order of the tabs.
fn appearances_view(all: Vec<Appearance>, manifest: &Manifest) -> impl IntoView + use<> {
    manifest
        .podcasts
        .iter()
        .filter_map(|p| {
            let episodes: Vec<Appearance> =
                all.iter().filter(|a| a.podcast == p.key).cloned().collect();
            (!episodes.is_empty()).then(|| {
                view! {
                    <p class="appearance-podcast">
                        <a href=href(&Route::Podcast(Some(p.key.clone())))>{p.name.clone()}</a>
                        <span class="muted">{format!(" · {}", episodes.len())}</span>
                    </p>
                    <ul>
                        {episodes.into_iter().map(|e| view! {
                            <li>
                                <span class="stance-date">{german_date(&e.date)}</span>
                                " "
                                {match e.url.filter(|u| is_link(u)) {
                                    Some(u) => external(u, e.title).into_any(),
                                    None => e.title.into_any(),
                                }}
                            </li>
                        }).collect_view()}
                    </ul>
                }
            })
        })
        .collect_view()
}

/// The blind checks of the axis values, each with the auditors' sources, folded.
fn audits_view(audits: Vec<Audit>) -> impl IntoView {
    let value = |v: Option<f64>| v.map(signed).unwrap_or_else(|| "kein Wert".into());
    view! {
        <p class="small muted">
            "Unabhängige Webrecherche, ohne Kenntnis des Werts in der Datenbank. „bisher“ ist der Wert zur Zeit der Prüfung."
        </p>
        <ul class="audit-list">
            {audits.into_iter().map(|a| {
                let head = format!(
                    "{} · Prüfung {} vom {}: {} (bisher {}){} · {}",
                    axis(&a.axis).name,
                    a.round,
                    german_date(&a.audited_at),
                    value(a.value),
                    value(a.previous),
                    a.confidence.as_deref().map(|c| format!(", Konfidenz {c}")).unwrap_or_default(),
                    a.outcome,
                );
                view! {
                    <li>
                        <details>
                            <summary>{head}</summary>
                            <p>{a.reasoning}</p>
                            {a.counter_evidence.map(|t| view! { <p class="small"><b>"Dagegen: "</b>{t}</p> })}
                            <ul class="audit-evidence">
                                {a.evidence.into_iter().map(|e| {
                                    let label = short_source_label(&e.source);
                                    let meta = [
                                        e.direction.map(|d| match d.as_str() {
                                            "+" => format!("spricht für {}", axis(&a.axis).high),
                                            "-" => format!("spricht für {}", axis(&a.axis).low),
                                            _ => "ausgewogen".to_string(),
                                        }),
                                        e.date,
                                        (!e.page_opened).then(|| "nur Suchtreffer".to_string()),
                                    ]
                                    .into_iter()
                                    .flatten()
                                    .collect::<Vec<_>>()
                                    .join(" · ");
                                    view! {
                                        <li>
                                            {e.position}
                                            <span class="small muted">{format!(" ({meta}) ")}</span>
                                            {is_link(&e.source).then(|| external(e.source.clone(), label))}
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        </details>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

/// All rounds side by side, newest first.
fn history_view(standings: &[Standing]) -> impl IntoView + use<> {
    let cell = |v: Option<f64>| v.map(signed).unwrap_or_else(|| "—".into());
    view! {
        <div class="table-wrap"><table class="result history">
            <thead><tr><th>"Runde"</th><th>"Stand"</th><th>"Taube/Falke"</th><th>"liberal/autoritär"</th><th>"kollektiv/individ."</th><th>"Israel/Palästina"</th><th>"Ukraine/Russland"</th><th>"Konfidenz"</th></tr></thead>
            <tbody>
                {standings.iter().map(|s| view! {
                    <tr>
                        <td>{s.round.trim_start_matches('r').to_string()}</td>
                        <td>{german_date(&s.assessed_at)}</td>
                        <td class="num">{cell(s.hd)}</td>
                        <td class="num">{cell(s.la)}</td>
                        <td class="num">{cell(s.ki)}</td>
                        <td class="num">{cell(s.ip)}</td>
                        <td class="num">{cell(s.ur)}</td>
                        <td>{s.confidence.clone().unwrap_or_else(|| "—".into())}</td>
                    </tr>
                }).collect_view()}
            </tbody>
        </table></div>
    }
}

fn section(class: &'static str, title: String, body: AnyView) -> AnyView {
    view! { <div class=class><h4>{title}</h4>{body}</div> }.into_any()
}

fn dossier_view(p: Person, full: bool, manifest: &Manifest) -> impl IntoView + use<> {
    let notebook = href(&Route::Notebook(Some(queries::person(&p.key))));
    let current = p.standings.first().cloned();
    let filled = |s: Option<String>| s.filter(|s| !s.trim().is_empty());
    let evidence = current.as_ref().and_then(|s| filled(s.evidence.clone()));
    let note = current.as_ref().and_then(|s| filled(s.note.clone()));
    let verified = current
        .as_ref()
        .map(|s| s.verified.clone())
        .unwrap_or_default();
    let sources: Vec<String> = current
        .iter()
        .flat_map(|s| s.sources.iter().filter(|u| is_link(u)).cloned())
        .collect();
    let history = (p.standings.len() > 1).then(|| history_view(&p.standings).into_any());
    let appearances = (!p.appearances.is_empty()).then(|| {
        (
            p.appearances.len(),
            appearances_view(p.appearances, manifest).into_any(),
        )
    });
    let title = if full {
        view! { <h1>{p.name}</h1> }.into_any()
    } else {
        view! { <h2 class="dossier-title">{p.name}</h2> }.into_any()
    };

    view! {
        {title}
        <div class="dossier">
            {(!p.hosts.is_empty()).then(|| view! {
                <p class="own-podcasts">
                    <span class="k">"Eigener Podcast"</span>
                    {p.hosts.into_iter().map(|h| view! {
                        " "<a href=href(&Route::Podcast(Some(h.key)))>{h.name}</a>
                    }).collect_view()}
                </p>
            })}
            {filled(p.identity).map(|t| view! { <p class="identity">{t}</p> })}
            {p.identity_uncertain.then(|| view! { <p><span class="badge warn">"Identität unsicher"</span></p> })}
            {filled(p.affiliation).map(|t| view! {
                <p class="affiliation"><span class="k">"Partei / Umfeld"</span> {t}</p>
            })}
            {match &current {
                Some(s) => standing_view(s).into_any(),
                None => view! {
                    <div class="badges"><span class="badge status-ne">"noch nicht recherchiert"</span></div>
                    <p class="small muted">"Für diese Person gibt es noch keine Einordnung."</p>
                }.into_any(),
            }}
            {evidence.map(|t| section("evidence", "Begründung".into(), view! { <p>{t}</p> }.into_any()))}
            {(!p.stances.is_empty()).then(|| section(
                "stances",
                format!("Belegte Positionen ({})", p.stances.len()),
                view! { <ul class="stance-list">{p.stances.into_iter().map(stance_item).collect_view()}</ul> }.into_any(),
            ))}
            {(!p.publications.is_empty()).then(|| section(
                "publications",
                format!("Werke ({})", p.publications.len()),
                view! { <ul>{p.publications.into_iter().map(publication_item).collect_view()}</ul> }.into_any(),
            ))}
            {appearances.map(|(n, body)| section("appearances", format!("Auftritte ({n})"), body))}
            {note.map(|t| section("note", "Anmerkung".into(), view! { <p>{t}</p> }.into_any()))}
            {history.map(|body| section("standings", "Einordnungen im Verlauf".into(), body))}
            {(!p.audits.is_empty()).then(|| section(
                "audits",
                format!("Gegenprüfungen ({})", p.audits.len()),
                audits_view(p.audits).into_any(),
            ))}
            {(full && !verified.is_empty()).then(|| section(
                "verified",
                format!("Geprüfte Fakten ({})", verified.len()),
                view! { <ul>{verified.into_iter().map(|f| view! { <li>{f}</li> }).collect_view()}</ul> }.into_any(),
            ))}
            {(!sources.is_empty()).then(|| section(
                "sources",
                format!("Quellen ({})", sources.len()),
                view! {
                    <ul>{sources.into_iter().map(|u| {
                        let label = short_source_label(&u);
                        view! { <li>{external(u, label)}</li> }
                    }).collect_view()}</ul>
                }.into_any(),
            ))}
            <p class="dossier-links"><a href=notebook>"Abfrage ansehen"</a></p>
        </div>
    }
}

/// Loads and shows one person. `full` adds the page heading and the checked facts.
#[component]
pub fn PersonDossier(key: String, #[prop(default = false)] full: bool) -> impl IntoView {
    let kb = expect_context::<Kb>();
    let manifest = expect_context::<RwSignal<Option<Manifest>>>();
    let sql = queries::person(&key);
    let person: Live<Option<Person>> = kb.live(move || sql.clone());
    move || match (person.get(), manifest.get()) {
        (Some(Ok(Some(p))), Some(m)) => dossier_view(p, full, &m).into_any(),
        (Some(Ok(None)), _) => {
            view! { <p class="error">{format!("Person „{key}“ nicht gefunden")}</p> }.into_any()
        }
        (Some(Err(e)), _) => view! { <p class="error">{e}</p> }.into_any(),
        _ if full && !kb.ready.get() => view! { <LoadSteps /> }.into_any(),
        _ => view! { <p class="loading">"Dossier lädt …"</p> }.into_any(),
    }
}
