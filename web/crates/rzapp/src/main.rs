//! The guest map. A static, client-side app: the corpus runs as SurrealDB (WebAssembly) in a web
//! worker (crates/rzworker) and every page shows the results of queries on it; this crate is the
//! Leptos UI. Built after the Omdurman Archive and the bavovniatko knowledge-base explorer.

mod data;
mod dossier;
mod kb;
mod loading;
mod notebook;
mod person;
mod router;
mod ui;
mod viewer;

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use rzcore::{Manifest, queries};
use wasm_bindgen::prelude::*;

use data::{Agreement, Podcast, german_date};
use kb::{Kb, Live};
use loading::LoadStatus;
use notebook::Notebook as NotebookPage;
use person::PersonPage;
use router::{Route, Router, href};
use viewer::Viewer;

/// Key of the person selected on a map; `plot3d.js` sets it via `window.rzOnSelect`.
#[derive(Clone, Copy)]
pub struct Selection(pub RwSignal<Option<String>>);

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

fn install_select_callback(selected: RwSignal<Option<String>>) {
    let cb = Closure::<dyn FnMut(String)>::new(move |key: String| selected.set(Some(key)));
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("rzOnSelect"), cb.as_ref());
    }
    cb.forget();
}

/// `plot3d.js` reports the 3D camera's eye after each turn, via `window.rzOnCamera(x, y, z)`.
fn install_camera_callback(camera: RwSignal<Option<[f64; 3]>>) {
    let cb = Closure::<dyn FnMut(f64, f64, f64)>::new(move |x: f64, y: f64, z: f64| {
        if [x, y, z].iter().all(|n| n.is_finite()) {
            camera.set(Some([x, y, z]));
        }
    });
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("rzOnCamera"), cb.as_ref());
    }
    cb.forget();
}

#[component]
fn App() -> impl IntoView {
    let kb = Kb::start();
    provide_context(kb);
    let Router(route) = Router::start();

    let manifest = RwSignal::new(None::<Manifest>);
    let manifest_error = RwSignal::new(None::<String>);
    provide_context(manifest);
    spawn_local(async move {
        match kb::fetch_manifest().await {
            Ok(m) => manifest.set(Some(m)),
            Err(e) => manifest_error.set(Some(e)),
        }
    });
    // The worker answers one query after the other; this slow one must not hold up the map.
    let after_map = RwSignal::new(false);
    Effect::new(move |_| {
        if kb.maps_ready.get() {
            set_timeout(move || after_map.set(true), Duration::ZERO);
        }
    });
    let podcasts: Live<Vec<Podcast>> = kb.live_when(move || after_map.get(), queries::podcasts);
    provide_context(podcasts);

    let selected = RwSignal::new(None::<String>);
    provide_context(Selection(selected));
    let map_view = viewer::MapView::new();
    provide_context(map_view);
    install_select_callback(selected);
    install_camera_callback(map_view.camera);
    // A map takes its selection from the address when it opens; other pages have none.
    Effect::new(move |_| {
        if !matches!(route.get(), Route::Podcast(_)) {
            selected.set(None);
        }
    });

    // The podcast a route shows: the named one, or the first.
    let shown = move |m: &Manifest, key: &Option<String>| {
        m.podcasts
            .iter()
            .find(|p| Some(&p.key) == key.as_ref())
            .or(m.podcasts.first())
            .cloned()
    };

    view! {
        <header class="site-header">
            <a class="brand" href="#/">
                <span class="title">"Podcast-Gästekarte"</span>
                <span class="subtitle">"Menschen · Positionen · Podcasts"</span>
            </a>
            <nav>
                {move || manifest.get().map(|m| m.podcasts.clone().into_iter().enumerate().map(|(i, p)| {
                    let key = p.key.clone();
                    let m = m.clone();
                    let active = move || match route.get() {
                        Route::Podcast(k) => shown(&m, &k).is_some_and(|s| s.key == key),
                        _ => false,
                    };
                    let to = href(&Route::Podcast((i > 0).then_some(p.key)));
                    view! { <a class="tab" class:active=active href=to>{p.name}</a> }
                }).collect_view())}
                <a class="tab" class:active=move || matches!(route.get(), Route::Notebook(_)) href="#/notebook">
                    "Notizbuch"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::About) href="#/about">
                    "Über die Karte"
                </a>
            </nav>
            <div class="header-side"><LoadStatus /></div>
        </header>
        <main>
            {move || match route.get() {
                Route::Podcast(key) => match manifest.get() {
                    Some(m) => shown(&m, &key).map(|p| view! { <Viewer podcast=p.key name=p.name /> }).into_any(),
                    None => view! {
                        <p class="loading">{move || manifest_error.get().unwrap_or_else(|| "Gästekarte lädt …".into())}</p>
                    }.into_any(),
                },
                Route::Person(key) => view! { <PersonPage key /> }.into_any(),
                Route::Notebook(q) => view! { <NotebookPage initial=q /> }.into_any(),
                Route::About => view! { <About /> }.into_any(),
            }}
        </main>
        <footer class="site-footer">
            <div>
                {move || manifest.get().map(|m| {
                    let records = |t: &str| {
                        let path = format!("data/{t}.surql");
                        m.files.iter().find(|f| f.path == path).map_or(0, |f| f.records)
                    };
                    format!(
                        "{} Personen · {} Folgen · {} Auftritte · {} Werke · Stand der Einordnungen {} · ",
                        records("person"), records("episode"), records("appeared_in"), records("publication"),
                        german_date(&m.as_of),
                    )
                })}
                <a href=href(&Route::About)>"Methode und Grenzen"</a>
            </div>
            <div class="fine">
                "SurrealDB 3.3 läuft als WebAssembly im Browser ("
                <a href="https://github.com/surrealdb/surrealdb/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">"Business Source License 1.1"</a>
                ") · Abfragen verlassen deinen Rechner nicht."
            </div>
        </footer>
    }
}

/// The spread of the blind checks, from `queries::agreement`.
#[component]
fn AgreementTable() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let rows: Live<Vec<Agreement>> = kb.live(queries::agreement);
    let share = |n: u64, of: u64| {
        if of == 0 {
            n.to_string()
        } else {
            format!("{} % ({n})", (n as f64 * 100.0 / of as f64).round())
        }
    };
    let axis_name = |a: &str| match a {
        "la" => "Liberal–autoritär",
        "ki" => "Kollektiv–individualistisch",
        "hd" => "Taube–Falke",
        "lr" => "Links–rechts (bis r9)",
        "ip" => "Israel/Palästina",
        "ur" => "Ukraine/Russland",
        _ => crate::data::axis(a).name,
    };
    // Per axis, the check that found the most values: the full one.
    let summary = move || {
        let rows = rows.get().and_then(Result::ok).unwrap_or_default();
        let mut parts = Vec::new();
        for axis in ["la", "ki", "ip", "ur"] {
            if let Some(r) = rows
                .iter()
                .filter(|r| r.axis == axis)
                .max_by_key(|r| r.mit_wert)
                && r.mit_wert > 0
            {
                parts.push(format!(
                    "{} {} % (Prüfung {}, {} Werte)",
                    axis_name(axis),
                    (r.ab_0_5 as f64 * 100.0 / r.mit_wert as f64).round(),
                    r.round,
                    r.mit_wert
                ));
            }
        }
        parts.join(", ")
    };
    view! {
        {move || match rows.get() {
            None => view! { <p class="small muted">"Abfrage läuft …"</p> }.into_any(),
            Some(Err(e)) => view! { <p class="error">{e}</p> }.into_any(),
            Some(Ok(list)) => view! {
                <div class="table-wrap">
                    <table class="result compact-table">
                        <thead><tr>
                            <th>"Achse"</th><th>"Prüfung"</th><th title="Werte mit Ergebnis / geprüfte Werte">"Werte"</th>
                            <th title="Abweichung bis 0,4">"≤ 0,4"</th><th title="Abweichung ab 0,5">"≥ 0,5"</th>
                            <th title="Abweichung ab 1,0">"≥ 1,0"</th><th title="Vorzeichen gewechselt">"± gewechselt"</th>
                            <th title="mittlere Abweichung">"Ø"</th>
                        </tr></thead>
                        <tbody>
                            {list.into_iter().map(|r| view! {
                                <tr>
                                    <td>{axis_name(&r.axis)}</td>
                                    <td>{format!("{} · {}", r.round, german_date(&r.datum))}</td>
                                    <td class="num">{format!("{} / {}", r.mit_wert, r.geprueft)}</td>
                                    <td class="num">{share(r.bis_0_4, r.mit_wert)}</td>
                                    <td class="num">{share(r.ab_0_5, r.mit_wert)}</td>
                                    <td class="num">{share(r.ab_1_0, r.mit_wert)}</td>
                                    <td class="num">{r.vorzeichen}</td>
                                    <td class="num">{r.mittel.map(|m| format!("{m:.2}").replace('.', ",")).unwrap_or_default()}</td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
                <p class="small muted">
                    "Werte: Prüfungen mit Ergebnis / geprüfte Werte. Spalten 4–6: wie weit das Ergebnis vom damaligen Wert abwich, "
                    "Anteil an den Werten mit Ergebnis. ± gewechselt: Ergebnis und damaliger Wert auf verschiedenen Seiten der Mitte. Ø: mittlere Abweichung."
                </p>
                <p>
                    "Anteil der Werte, die um 0,5 oder mehr abwichen, in der jeweils vollständigen Prüfung: " {summary} ". Taube–Falke hat noch keine gespeicherte Prüfung; in der Erprobung stimmten zwei unabhängige Recherchen zu 30 Personen "
                    "mit r = 0,98 überein (mittlere Abweichung 0,20). Links–rechts steht in der Tabelle nur noch als Verlauf. "
                    <a href=href(&Route::Notebook(Some(queries::agreement())))>"Abfrage ansehen"</a>
                </p>
            }.into_any(),
        }}
    }
}

#[component]
fn About() -> impl IntoView {
    let podcasts = expect_context::<Live<Vec<Podcast>>>();
    let rows = move || podcasts.get().and_then(Result::ok).unwrap_or_default();
    view! {
        <article class="about prose">
            <div class="page-head">
                <h1>"Über diese Karte"</h1>
                <p class="lede">
                    "Menschen in deutschen Politik- und Gesellschaftspodcasts, eingeordnet auf drei Kernachsen und, wo belegbar, zu Israel/Palästina und Ukraine/Russland — "
                    "als Datenbank, die man selbst im Browser befragen kann."
                </p>
            </div>

            <h2>"Was hier steht"</h2>
            <p>
                "Im Mittelpunkt der Datenbank stehen Personen. An ihnen hängen ihre Einordnungen mit Begründung und Quellen, "
                "ihre belegten Einzelpositionen, ihre Werke, ihre eigenen Podcasts und die Folgen, in denen sie zu Gast waren. "
                "Jede Karte und jede Liste auf dieser Seite ist das Ergebnis einer Abfrage auf diese Daten; "
                "„Abfrage ansehen“ öffnet sie im Notizbuch."
            </p>
            <div class="table-wrap">
                <table class="result">
                    <thead><tr>
                        <th>"Podcast"</th><th>"Hosts"</th><th>"Zeitraum"</th><th>"Folgen"</th><th>"Gäste"</th>
                        <th>"Auftritte"</th><th>"ohne belegte Kernachse"</th>
                    </tr></thead>
                    <tbody>
                        {move || rows().into_iter().map(|p| {
                            let period = p.period();
                            view! {
                                <tr>
                                    <td><a href=href(&Route::Podcast(Some(p.key)))>{p.name}</a></td>
                                    <td>{p.hosts.into_iter().map(|h| h.name).collect::<Vec<_>>().join(", ")}</td>
                                    <td>{period}</td>
                                    <td class="num">{p.episodes}</td>
                                    <td class="num">{p.guests}</td>
                                    <td class="num">{p.appearances}</td>
                                    <td class="num">{p.unrated}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
            <p class="small muted">"Gäste können in mehreren Podcasts auftreten. Hosts sind ebenfalls als Personen erfasst, aber zum Teil noch nicht recherchiert."</p>

            <h2>"Die Achsen"</h2>
            <p>"Jede Achse läuft kontinuierlich von −2,0 bis +2,0 (auf eine Nachkommastelle kalibriert). 0,0 ist die Mitte; "<code>"NONE"</code>" heißt, dass sich die Position nicht belegen ließ."</p>
            <p>"Liberal–autoritär und kollektivistisch–individualistisch sind seit Dezember 2026 an den Positionen der deutschen Parteien im "
                <a href="https://www.chesdata.eu/" target="_blank" rel="noopener">"Chapel Hill Expert Survey 2024"</a>
                " ausgerichtet: Die CDU liegt etwa bei +0,6, die SPD bei −0,6, die Grünen bei −1,4 und die AfD bei +1,8 liberal–autoritär. "
                "Auf diesen beiden Achsen wird jede Person im deutschen Parteienspektrum verortet, auch wer nicht aus Deutschland kommt. "
                "Taube–Falke ist nicht an Parteien verankert, sondern beruht nur auf den eigenen Aussagen der Person. "
                "Die Achse Taube–Falke ersetzt seit Dezember 2026 links–rechts: Links–rechts ergab sich fast vollständig aus den beiden anderen Kernachsen "
                "(R² = 0,95) und sagte über die Personen kaum etwas Eigenes."</p>
            <ul class="axis-help wide">
                <li><b>"Liberal ↔ Autoritär"</b>" — −2,0 liberal, +2,0 autoritär bzw. ordnungsorientiert (+1,0 heißt ordnungsorientiert, nicht demokratiefeindlich)."</li>
                <li><b>"Kollektivistisch ↔ Individualistisch"</b>" — −2,0 kollektivistisch, +2,0 individualistisch, vor allem Wirtschaft und Soziales."</li>
                <li><b>"Taube ↔ Falke"</b>" — Haltung zu militärischer Gewalt und Abschreckung, gleich welcher Konflikt: −2,0 Taube, +2,0 Falke. "
                    "Berechnet als Mittel aus fünf Fragen (Verteidigungsausgaben, Wehrdienst, Waffenlieferungen und -exporte, NATO-Abschreckung, Auslandseinsätze), "
                    "von denen mindestens zwei belegt sein müssen; jede beantwortete Frage steht als Position im Dossier."</li>
                <li><b>"Israel / Palästina (optional)"</b>" — −2,0 klar palästinensisch-solidarisch bzw. scharf israel-kritisch, 0,0 ausgewogen, +2,0 klar pro-israelisch. Nur gesetzt, wo eine öffentliche Position erfasst ist; bei den meisten Personen offen."</li>
                <li><b>"Ukraine / Russland (optional)"</b>" — Haltung zu Russlands Krieg gegen die Ukraine: −2,0 klar russlandnah (Kreml-Narrative, gegen Sanktionen und Hilfe), −1,0 gegen Waffenlieferungen und für sofortige Verhandlungen, 0,0 ausgewogen, +1,0 für Unterstützung der Ukraine, +2,0 klar pro-ukrainisch. Ebenfalls nur gesetzt, wo eine Position erfasst ist."</li>
            </ul>
            <p class="small muted">
                "Die Konfidenz bezieht sich auf die drei Kernachsen, der Status vorerst nur auf kollektiv–individualistisch und liberal–autoritär: Zu militärischen Fragen haben sich viele Gäste nie öffentlich geäußert. Die Israel/Palästina-Werte stammen aus einer "
                "eigenen, späteren Durchsicht der erfassten Positionen und wurden blind gegengeprüft, teils nur mit begrenzter Suche; einige sind vorläufig. "
                "Die Ukraine/Russland-Werte stammen ebenso aus den erfassten Positionen. Beide Achsen wurden im Dezember 2026 vollständig blind gegengeprüft (Ergebnis unten); "
                "jede Prüfung steht mit ihren Quellen auf der Personenseite unter „Gegenprüfungen“. "
                "Auf der Karte lassen sich unter „Fläche“ zwei beliebige Achsen gegeneinander stellen, unter „Eine Achse“ jede allein. "
                "Taube–Falke und Ukraine/Russland hängen eng zusammen (r = 0,92 in der Erprobung): Wer in Deutschland 2022–2026 für militärische Mittel eintritt, "
                "unterstützt meist auch die Ukraine. Ukraine/Russland sagt, auf welcher Seite jemand steht, Taube–Falke, welche Mittel er oder sie für richtig hält. "
                "Weitere Aussagen stehen als belegte Einzelpositionen (Stances) im jeweiligen Dossier."
            </p>

            <h2>"Qualitätssicherung & Audit"</h2>
            <p>
                "Liberal–autoritär, kollektivistisch–individualistisch und bis Runde r9 links–rechts wurden nach der Recherche unabhängig geprüft (Blind-Audit bzw. systematischer Qualitätsabgleich: "
                "Prüfer ohne Einsicht in bestehende Werte/Belege, wo anwendbar). Die Übereinstimmung lag über die Achsen bei "
                "r = 0,95–0,99 (mittlere Abweichung 0,11–0,20 Punkte, ohne systematischen Bias); größere Abweichungen wurden "
                "anhand von Primärquellen abgeglichen. Diese Prüfungen sind nur in den Audit-Dateien im Repository dokumentiert, nicht in der Datenbank. "
                "Für Taube–Falke wurden in der Erprobung 30 Personen zweimal unabhängig recherchiert: r = 0,98, mittlere Abweichung 0,20."
            </p>
            <h3>"Wie genau ist ein einzelner Wert?"</h3>
            <p>
                "Für die Kernachsen (150 Personen durch ein Modell einer anderen Familie) sowie für Israel/Palästina und Ukraine/Russland steht jede Blind-Prüfung mit ihren Quellen in der Tabelle "<code>"audit"</code>". "
                "Die Tabelle vergleicht das Ergebnis jeder Prüfung mit dem Wert, der zu diesem Zeitpunkt in der Datenbank stand; "
                "die Prüfenden kannten ihn nicht."
            </p>
            <AgreementTable />
            <p>
                "Ein einzelner Wert ist deshalb als ungefähre Lage zu lesen, nicht als Messpunkt: Liegen zwei Personen weniger als etwa 0,5 auseinander, "
                "ist der Unterschied nicht belastbar. Größere Abweichungen wurden übernommen, wenn die Belege der Prüfung stark genug waren "
                "(„übernommen“ auf der Personenseite). Die Tabelle zeigt also, wie stark unabhängige Recherchen nach derselben Methode streuen, "
                "nicht unmittelbar, wie genau die heutigen Werte sind. Ein Abgleich mit unabhängigen Daten (Dezember 2026) ergab für die Abgeordneten "
                "dieselbe Reihenfolge der Parteien wie im Chapel Hill Expert Survey, aber eine um etwa 20 % gestreckte Skala und Union und FDP auf dem damaligen links–rechts zu weit rechts; "
                "daraufhin wurden die Kernachsen in Runde r9 neu an den Parteiwerten ausgerichtet. Namentliche Abstimmungen stützen die Werte auf liberal–autoritär und "
                "kollektivistisch–individualistisch; für Ukraine/Russland und Waffenlieferungen taugen sie nicht, weil dort Regierung gegen Opposition stimmt. "
                "Die Abstimmungen über Auslandseinsätze der Bundeswehr passen zu Taube–Falke (r = 0,70)."
            </p>

            <h2>"Wie die Einordnung entsteht"</h2>
            <p>
                "Zu jeder Person sammelt die Recherche öffentliche Quellen und formuliert eine Begründung. "
                "Der Status sagt, wie weit das gediehen ist: "
                <span class="badge status-eingeordnet">"eingeordnet"</span>", "
                <span class="badge status-teilweise">"teilweise"</span>" oder "
                <span class="badge status-ne">"nicht eingeordnet"</span>". Die Konfidenz "
                <span class="badge conf-hoch">"hoch"</span>", "
                <span class="badge conf-mittel">"mittel"</span>", "
                <span class="badge conf-niedrig">"niedrig"</span>" bewertet die Belastbarkeit der Belege. "
                "Im Dossier jeder Person stehen Begründung, Anmerkungen und Quellen. Frühere Einordnungen bleiben erhalten; "
                "gezeigt wird immer die jüngste."
            </p>
            <p>
                "Das ist keine objektive Vermessung. Es ist eine nachvollziehbare, mit Quellen belegte Einschätzung, "
                "die sich mit neuer Recherche ändern kann — und die man mit den Rohdaten im Notizbuch selbst "
                "überprüfen und anders auswerten kann."
            </p>

            <h2>"Was hier fehlt"</h2>
            <ul>
                <li>"Nicht jeder Gast hat alle drei Kernachsen. Auf einer Karte erscheint, wer auf den gezeigten Achsen einen Wert hat; alle übrigen sind über Suche, Filter und die Gästeliste erreichbar."</li>
                <li>"Werke sind nur erfasst, soweit sie bei der Recherche zur Einordnung genannt wurden. Die Listen sind nicht vollständig."</li>
                <li>"Fehlende Werte werden nie als 0,0 behandelt."</li>
                <li>"Ein Podcast-Gast zu sein, heißt nicht, dass jemand zu jedem Thema spricht. Die Achsen fassen zusammen, was öffentlich belegt ist."</li>
            </ul>

            <h2>"Technik"</h2>
            <p>
                "Diese Seite ist reines Static Hosting. Beim Öffnen startet SurrealDB 3.3 als WebAssembly in einem Web-Worker, "
                "lädt den Datensatz und wird schreibgeschützt versiegelt; danach beantwortet sie alle Abfragen im Browser. "
                "Die Engine bleibt im Browser-Speicher, damit der nächste Besuch schneller startet. "
                "Die Diagramme zeichnet Plotly (gl3d-Teilpaket). Kein Server sieht deine Abfragen. Gebaut mit Leptos. "
                "Die Adresse in der Browserzeile hält die ganze Ansicht fest (Achsen, Filter, Suche, gewählte Person, Blickwinkel im Raum); "
                "wer sie kopiert, teilt genau das, was auf dem Bildschirm steht."
            </p>
        </article>
    }
}
