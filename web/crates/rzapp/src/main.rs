//! The Ronzheimer guest map. A static, client-side app: the corpus runs as SurrealDB
//! (WebAssembly) in a web worker (crates/rzworker); this crate is the Leptos UI.
//! Built after the Omdurman Archive and the bavovniatko knowledge-base explorer.

mod data;
mod dossier;
mod kb;
mod notebook;
mod person;
mod router;
mod ui;
mod viewer;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use data::ViewerBundle;
use kb::{BUILD, Kb, Status};
use notebook::Notebook as NotebookPage;
use person::PersonPage;
use router::{Route, Router, href};
use viewer::Viewer as CloudPage;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Podcast {
    Ronzheimer,
    Ungeskriptet,
    JungUndNaiv,
}

impl Podcast {
    pub fn label(self) -> &'static str {
        match self {
            Podcast::Ronzheimer => "Ronzheimer",
            Podcast::Ungeskriptet => "{ungeskriptet}",
            Podcast::JungUndNaiv => "Jung & Naiv",
        }
    }
}

/// The currently selected person; `plot3d.js` sets it via `window.rzOnSelect`.
#[derive(Clone, Copy)]
pub struct Selection(pub RwSignal<Option<String>>);

/// Controls on-demand loading of podcast bundles.
#[derive(Clone, Copy)]
pub struct BundleTriggers {
    pub need_rz: RwSignal<bool>,
    pub need_ug: RwSignal<bool>,
    pub need_jn: RwSignal<bool>,
}

/// Eagerly loaded dataset for Ronzheimer (`data/viewer.json`).
#[derive(Clone, Copy)]
pub struct ViewerData(pub LocalResource<Result<ViewerBundle, String>>);

/// Eagerly loaded dataset for {ungeskriptet} (`data/ungeskriptet.json`).
#[derive(Clone, Copy)]
pub struct UngeskriptetData(pub LocalResource<Result<ViewerBundle, String>>);

/// Eagerly loaded dataset for Jung & Naiv (`data/jungundnaiv.json`).
#[derive(Clone, Copy)]
pub struct JungUndNaivData(pub LocalResource<Result<ViewerBundle, String>>);

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

fn install_select_callback(selected: RwSignal<Option<String>>) {
    let cb = Closure::<dyn FnMut(String)>::new(move |id: String| selected.set(Some(id)));
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("rzOnSelect"), cb.as_ref());
    }
    cb.forget();
}

#[component]
fn App() -> impl IntoView {
    let kb = Kb::new();
    provide_context(kb);
    let Router(route) = Router::start();
    provide_context(Router(route));
    let need_rz = RwSignal::new(false);
    let need_ug = RwSignal::new(false);
    let need_jn = RwSignal::new(false);
    provide_context(BundleTriggers {
        need_rz,
        need_ug,
        need_jn,
    });
    Effect::new(move |_| match route.get() {
        Route::Ungeskriptet | Route::UngeskriptetPerson(_) => need_ug.set(true),
        Route::JungUndNaiv | Route::JungUndNaivPerson(_) => need_jn.set(true),
        Route::About => {
            need_rz.set(true);
            need_ug.set(true);
            need_jn.set(true);
        }
        _ => need_rz.set(true),
    });
    let viewer_data = LocalResource::new(move || {
        let go = need_rz.get();
        async move {
            if go {
                data::fetch_viewer_bundle(BUILD).await
            } else {
                Err(String::new())
            }
        }
    });
    provide_context(ViewerData(viewer_data));
    let ungeskriptet_data = LocalResource::new(move || {
        let go = need_ug.get();
        async move {
            if go {
                data::fetch_ungeskriptet_bundle(BUILD).await
            } else {
                Err(String::new())
            }
        }
    });
    provide_context(UngeskriptetData(ungeskriptet_data));
    let jungundnaiv_data = LocalResource::new(move || {
        let go = need_jn.get();
        async move {
            if go {
                data::fetch_jungundnaiv_bundle(BUILD).await
            } else {
                Err(String::new())
            }
        }
    });
    provide_context(JungUndNaivData(jungundnaiv_data));
    let selected = RwSignal::new(None::<String>);
    provide_context(Selection(selected));
    install_select_callback(selected);
    Effect::new(move |_| {
        let _ = route.get();
        selected.set(None);
    });

    view! {
        <header class="site-header">
            <a class="brand" href="#/">
                <span class="title">"Podcast-Gästekarte"</span>
                <span class="subtitle">"Drei Achsen · Ronzheimer, {ungeskriptet} & Jung & Naiv"</span>
            </a>
            <nav>
                <a class="tab" class:active=move || matches!(route.get(), Route::Home | Route::Person(_)) href="#/">
                    "Ronzheimer"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::Ungeskriptet | Route::UngeskriptetPerson(_)) href="#/ungeskriptet">
                    "{ungeskriptet}"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::JungUndNaiv | Route::JungUndNaivPerson(_)) href="#/jungundnaiv">
                    "Jung & Naiv"
                </a>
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
                Route::Home => view! { <div class="podcast-ronzheimer"><CloudPage podcast=Podcast::Ronzheimer /></div> }.into_any(),
                Route::Person(key) => view! { <PersonPage slug=key podcast=Podcast::Ronzheimer /> }.into_any(),
                Route::Ungeskriptet => view! { <article class="podcast-ungeskriptet"><CloudPage podcast=Podcast::Ungeskriptet /></article> }.into_any(),
                Route::UngeskriptetPerson(key) => view! { <PersonPage slug=key podcast=Podcast::Ungeskriptet /> }.into_any(),
                Route::JungUndNaiv => view! { <article class="podcast-jungundnaiv"><CloudPage podcast=Podcast::JungUndNaiv /></article> }.into_any(),
                Route::JungUndNaivPerson(key) => view! { <PersonPage slug=key podcast=Podcast::JungUndNaiv /> }.into_any(),
                Route::Notebook(q) => view! { <NotebookPage initial=q /> }.into_any(),
                Route::About => view! { <About /> }.into_any(),
            }}
        </main>
        <footer class="site-footer">
            <div>
                {move || {
                    let (pod, t) = match route.get() {
                        Route::Ungeskriptet | Route::UngeskriptetPerson(_) => (
                            Podcast::Ungeskriptet,
                            ungeskriptet_data.get().and_then(Result::ok).map(|b| b.tables).unwrap_or_default(),
                        ),
                        Route::JungUndNaiv | Route::JungUndNaivPerson(_) => (
                            Podcast::JungUndNaiv,
                            jungundnaiv_data.get().and_then(Result::ok).map(|b| b.tables).unwrap_or_default(),
                        ),
                        _ => (
                            Podcast::Ronzheimer,
                            viewer_data
                                .get()
                                .and_then(Result::ok)
                                .map(|b| b.tables)
                                .unwrap_or_else(|| kb.tables.get()),
                        ),
                    };
                    let n = |k: &str| t.get(k).copied().unwrap_or(0);
                    let label = format!("{}: ", pod.label());
                    view! {
                        <span>{format!(
                            "{label}{} Gäste · {} Folgen · {} Auftritte · {} Positionen",
                            n("person"), n("episode"), n("appeared_in"), n("stance")
                        )}</span>
                    }
                }}
                " · Datenstand 15. Dezember 2026 · "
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

#[component]
fn LoadStatus() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let jd = expect_context::<JungUndNaivData>();
    let Router(route) = expect_context::<Router>();
    move || match kb.status.get() {
        Status::Idle => {
            let active = match route.get() {
                Route::Ungeskriptet | Route::UngeskriptetPerson(_) => ud.0.get(),
                Route::JungUndNaiv | Route::JungUndNaivPerson(_) => jd.0.get(),
                _ => vd.0.get(),
            };
            match active {
                Some(Ok(b)) => view! {
                    <div class="status ready">{format!("{} Gäste · bereit", b.people.len())}</div>
                }
                .into_any(),
                Some(Err(e)) if !e.is_empty() => {
                    view! { <div class="status failed">{format!("Laden fehlgeschlagen: {e}")}</div> }
                        .into_any()
                }
                _ => view! { <div class="status loading">"Gästekarte lädt …"</div> }.into_any(),
            }
        }
        Status::Loading(p) if p.file == "wasm" => view! {
            <div class="status loading" title="SurrealDB WebAssembly-Engine wird geladen">
                <span>"SurrealDB-Engine lädt …"</span>
                <progress></progress>
            </div>
        }
        .into_any(),
        Status::Loading(p) => {
            let pct = (p.done_bytes as f64 / p.total_bytes.max(1) as f64 * 100.0).round();
            view! {
                <div class="status loading" title=p.file.clone()>
                    <span>{format!("Notizbuch-DB lädt … {pct}%")}</span>
                    <progress max="100" value=pct.to_string()></progress>
                </div>
            }
            .into_any()
        }
        Status::Ready { tables, ms, .. } => {
            let rows: u64 = tables.values().sum();
            view! {
                <div class="status ready">{format!("{rows} Datensätze · {:.1} s", ms / 1000.0)}</div>
            }
            .into_any()
        }
        Status::Failed(e) => {
            view! { <div class="status failed">{format!("Laden fehlgeschlagen: {e}")}</div> }
                .into_any()
        }
    }
}

#[component]
fn About() -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let jd = expect_context::<JungUndNaivData>();
    view! {
        <article class="about prose">
            <div class="page-head">
                <h1>"Über diese Karte"</h1>
                <p class="lede">
                    "Die Gäste von RONZHEIMER., {ungeskriptet} und Jung & Naiv, eingeordnet auf drei kontinuierlichen Achsen — "
                    "und als gemeinsame Datenbank, die man selbst im Browser befragen kann."
                </p>
            </div>

            <h2>"Was hier steht"</h2>
            <p>
                "Die Gästekarte erfasst drei deutsche Politik- und Gesellschaftspodcasts im Zeitraum 2025/2026 auf derselben "
                "dreiachsigen Skala: "<b>"RONZHEIMER."</b>" (Paul Ronzheimer & Filipp Piatov: 714 Folgen, 307 Gäste, 588 Auftritte), "
                <b>"{ungeskriptet}"</b>" (Ben Berndt: 249 Folgen, 198 Gäste, 256 Auftritte) sowie "
                <b>"Jung & Naiv"</b>" (Tilo Jung: 157 Folgen, 143 Gäste, 185 Auftritte; Gäste können in mehreren Podcasts auftreten). "
                "Alle Personen, Folgen, Bewertungen und belegten Einzelpositionen (Stances) liegen vereint in einer "
                "SurrealDB-Datenbank, die im Notizbuch direkt im Browser abgefragt werden kann."
            </p>

            <h2>"Die drei Achsen"</h2>
            <p>"Jede Achse läuft kontinuierlich von −2,0 bis +2,0 (auf eine Nachkommastelle kalibriert). 0,0 ist die Mitte; "<code>"NONE"</code>" heißt, dass sich die Position nicht belegen ließ."</p>
            <ul class="axis-help wide">
                <li><b>"Links ↔ Rechts"</b>" — wirtschafts- und gesellschaftspolitische Gesamtposition, −2,0 links, +2,0 rechts."</li>
                <li><b>"Liberal ↔ Autoritär"</b>" — −2,0 liberal, +2,0 autoritär bzw. ordnungsorientiert (+1,0 heißt ordnungsorientiert, nicht demokratiefeindlich)."</li>
                <li><b>"Kollektivistisch ↔ Individualistisch"</b>" — −2,0 kollektivistisch, +2,0 individualistisch, vor allem Wirtschaft und Soziales."</li>
            </ul>
            <p class="small muted">
                "Außen- und Sicherheitspolitik ist keine eigene Achse. Sie ist ein Faktor, der in die drei Achsen "
                "einfließt, wo er für die Einordnung aussagekräftig ist; sonstige außen- und innenpolitische "
                "Aussagen stehen als belegte Einzelpositionen (Stances) im jeweiligen Dossier."
            </p>

            <h2>"Qualitätssicherung & Audit"</h2>
            <p>
                "Alle eingeordneten Gäste wurden nach der Recherche unabhängig geprüft (Blind-Audit bzw. systematischer Qualitätsabgleich: "
                "Prüfer ohne Einsicht in bestehende Werte/Belege, wo anwendbar). Die Übereinstimmung lag über die Achsen bei "
                "r = 0,95–0,99 (mittlere Abweichung 0,11–0,20 Punkte, ohne systematischen Bias); größere Abweichungen wurden "
                "anhand von Primärquellen abgeglichen und dokumentiert (siehe Audit-Dateien im Repository)."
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
                "Im Dossier jeder Person stehen Begründung, Anmerkungen und Quellen."
            </p>
            <p>
                "Das ist keine objektive Vermessung. Es ist eine nachvollziehbare, mit Quellen belegte Einschätzung, "
                "die sich mit neuer Recherche ändern kann — und die man mit den Rohdaten im Notizbuch selbst "
                "überprüfen und anders auswerten kann."
            </p>

            <h2>"Was hier fehlt"</h2>
            <ul>
                <li>"Nicht jeder Gast hat alle drei Achsen (z. B. 31 von 307 bei Ronzheimer, 39 von 198 bei {ungeskriptet}, 28 von 143 bei Jung & Naiv ohne belegte Achse). Auf den drei 2D-Projektionen erscheinen alle Gäste mit dem jeweiligen Achsenpaar; alle übrigen sind über Suche, Filter und die Gästeliste erreichbar."</li>
                <li>"Fehlende Werte werden nie als 0,0 behandelt."</li>
                <li>"Ein Podcast-Gast zu sein, heißt nicht, dass jemand zu jedem Thema spricht. Die Achsen fassen zusammen, was öffentlich belegt ist."</li>
            </ul>

            <h2>"Technik"</h2>
            <p>
                "Diese Seite ist reines Static Hosting. Karte und Dossiers laden direkt aus kompakten JSON-Bundles "
                "(ohne Wartezeit auf WebAssembly); für das Notizbuch startet SurrealDB 3.3 als WebAssembly in einem "
                "Web-Worker und wird schreibgeschützt versiegelt. Die Diagramme zeichnet Plotly (gl3d-Teilpaket). "
                "Kein Server sieht deine Abfragen. Gebaut mit Leptos."
            </p>
            <h2>"Datenstand"</h2>
            <p class="small muted">"RONZHEIMER."</p>
            <div class="chips wide">
                {move || {
                    let t = vd.0.get().and_then(Result::ok).map(|b| b.tables).unwrap_or_default();
                    t.into_iter().map(|(table, n)| view! {
                        <span class="chip">{format!("{table} {n}")}</span>
                    }).collect_view()
                }}
            </div>
            <p class="small muted">"{ungeskriptet}"</p>
            <div class="chips wide">
                {move || {
                    let t = ud.0.get().and_then(Result::ok).map(|b| b.tables).unwrap_or_default();
                    t.into_iter().map(|(table, n)| view! {
                        <span class="chip">{format!("{table} {n}")}</span>
                    }).collect_view()
                }}
            </div>
            <p class="small muted">"Jung & Naiv"</p>
            <div class="chips wide">
                {move || {
                    let t = jd.0.get().and_then(Result::ok).map(|b| b.tables).unwrap_or_default();
                    t.into_iter().map(|(table, n)| view! {
                        <span class="chip">{format!("{table} {n}")}</span>
                    }).collect_view()
                }}
            </div>
        </article>
    }
}
