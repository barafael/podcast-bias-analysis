//! A podcast's guest map: 2D projections and a 3D point cloud of the three axes, filter buttons, and
//! the guest list with dossier. Everything shown is the result of a query in `rzcore::queries`.

use std::time::Duration;

use leptos::prelude::*;
use rzcore::queries::{self, CONFIDENCES, Filter};
use serde::Serialize;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::Selection;
use crate::data::{
    AXES, FilterCount, Guest, MapPoint, Podcast, axis, axis_pill, axis_word, conf_label, signed,
    topics_matching,
};
use crate::dossier::PersonDossier;
use crate::kb::{Kb, Live};
use crate::loading::LoadSteps;
use crate::router::{Route, href, valid_key};

const CONF_NAMES: [&str; 4] = ["hoch", "mittel", "niedrig", "ohne Beleg"];
const STATUSES: [&str; 2] = ["eingeordnet", "teilweise"];

/// How a map is drawn: two axes on a plane, the three core axes in space, or one axis alone.
const KINDS: [(&str, &str, &str); 3] = [
    ("2d", "Fläche", "Zwei Achsen gegeneinander"),
    ("3d", "Raum", "Die drei Kernachsen im drehbaren Raum"),
    (
        "1d",
        "Eine Achse",
        "Eine Achse allein: alle, zu denen ein Wert erfasst ist",
    ),
];

/// The view kinds as they are spelled in a link.
const KIND_SLUGS: [(&str, &str); 3] = [("2d", "flaeche"), ("3d", "raum"), ("1d", "achse")];

/// Everything a map shows, as it is written after `?` in the address. Only what differs from
/// the defaults is written, so an untouched map keeps a bare `#/<podcast>`.
#[derive(Clone, PartialEq)]
struct Shared {
    kind: &'static str,
    x: &'static str,
    y: &'static str,
    one: &'static str,
    jitter: bool,
    labels: bool,
    unknown: bool,
    camera: Option<[f64; 3]>,
    search: String,
    conf: [bool; 4],
    status: [bool; 2],
    person: Option<String>,
}

/// `key=value` pairs for `router::replace_params`.
fn share_params(v: &Shared) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let off = |b: bool| (!b).then(|| "aus".to_string());
    let list = |names: &[&str], on: &[bool]| {
        on.contains(&false).then(|| {
            names
                .iter()
                .zip(on)
                .filter(|(_, on)| **on)
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
                .join(",")
        })
    };
    let mut put = |k: &'static str, v: Option<String>| {
        if let Some(v) = v {
            out.push((k, v));
        }
    };
    let slug = KIND_SLUGS
        .iter()
        .find(|(k, _)| *k == v.kind)
        .map(|(_, s)| *s);
    put(
        "ansicht",
        (v.kind != "2d").then(|| slug.unwrap_or("flaeche").to_string()),
    );
    if v.kind == "2d" {
        put("x", (v.x != "lr").then(|| v.x.to_string()));
        put("y", (v.y != "la").then(|| v.y.to_string()));
        put("unbekannte", off(v.unknown));
    }
    if v.kind == "1d" {
        put("achse", (v.one != "ip").then(|| v.one.to_string()));
    } else {
        put("entzerren", off(v.jitter));
    }
    put("namen", off(v.labels));
    if v.kind == "3d" {
        put(
            "kamera",
            v.camera.map(|c| c.map(|n| format!("{:.2}", n)).join(",")),
        );
    }
    let search = v.search.trim();
    put("suche", (!search.is_empty()).then(|| search.to_string()));
    put("konfidenz", list(&CONFIDENCES, &v.conf));
    put("status", list(&STATUSES, &v.status));
    put("person", v.person.clone());
    out
}

/// Applies a link's parameters. Map settings it leaves out stay as they are, so switching
/// podcast keeps the view; filters and the selection belong to one podcast and start empty.
fn read_params(view: MapView) -> (String, [bool; 4], [bool; 2], Option<String>) {
    let params = crate::router::params();
    let get = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let axis_key = |k: &str| {
        get(k)
            .and_then(|v| AXES.iter().find(|a| a.key == v))
            .map(|a| a.key)
    };
    let flag = |k: &str, signal: RwSignal<bool>| match get(k) {
        Some("aus") => signal.set(false),
        Some("an") => signal.set(true),
        _ => {}
    };
    if let Some(kind) = get("ansicht").and_then(|v| KIND_SLUGS.iter().find(|(_, s)| *s == v)) {
        view.kind.set(kind.0);
    }
    if let Some(x) = axis_key("x") {
        view.x_axis.set(x);
    }
    if let Some(y) = axis_key("y").filter(|y| *y != view.x_axis.get_untracked()) {
        view.y_axis.set(y);
    }
    if let Some(a) = axis_key("achse") {
        view.one_axis.set(a);
    }
    flag("entzerren", view.jitter);
    flag("namen", view.labels);
    flag("unbekannte", view.unknown);
    let camera = get("kamera").and_then(|v| {
        let n: Vec<f64> = v.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        let ok = n.len() == 3 && n.iter().all(|n| n.is_finite() && n.abs() <= 20.0);
        ok.then(|| [n[0], n[1], n[2]])
    });
    if camera.is_some() {
        view.camera.set(camera);
    }
    let chosen = |k: &str, names: &[&str]| -> Option<Vec<bool>> {
        let v = get(k)?;
        let on: Vec<&str> = v.split(',').collect();
        Some(names.iter().map(|n| on.contains(n)).collect())
    };
    let mut conf = [true; 4];
    if let Some(c) = chosen("konfidenz", &CONFIDENCES) {
        conf.copy_from_slice(&c);
    }
    let mut status = [true; 2];
    if let Some(c) = chosen("status", &STATUSES) {
        status.copy_from_slice(&c);
    }
    let person = get("person").filter(|k| valid_key(k)).map(str::to_string);
    (
        get("suche").unwrap_or_default().to_string(),
        conf,
        status,
        person,
    )
}

/// How the maps are drawn. Shared by all podcasts, so switching podcast keeps the view.
#[derive(Clone, Copy)]
pub struct MapView {
    /// `2d`, `3d` or `1d`, see `KINDS`.
    kind: RwSignal<&'static str>,
    x_axis: RwSignal<&'static str>,
    y_axis: RwSignal<&'static str>,
    one_axis: RwSignal<&'static str>,
    jitter: RwSignal<bool>,
    labels: RwSignal<bool>,
    /// In views with `ip` or `ur`: show people without a core value too, at 0.
    unknown: RwSignal<bool>,
    /// Where the 3D camera's eye is, once the view was turned; `plot3d.js` reports it.
    pub camera: RwSignal<Option<[f64; 3]>>,
}

impl MapView {
    pub fn new() -> Self {
        Self {
            kind: RwSignal::new("2d"),
            x_axis: RwSignal::new("lr"),
            y_axis: RwSignal::new("la"),
            one_axis: RwSignal::new("ip"),
            jitter: RwSignal::new(true),
            labels: RwSignal::new(true),
            unknown: RwSignal::new(true),
            camera: RwSignal::new(None),
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
struct PlotPoint {
    id: String,
    name: String,
    x: f64,
    y: f64,
    z: f64,
    /// Every axis by key, `null` where there is no value.
    v: std::collections::BTreeMap<&'static str, Option<f64>>,
    conf: &'static str,
    hover: String,
    /// A value on a shown axis is unknown and drawn at 0.
    open: bool,
}

#[derive(Serialize)]
struct Opts {
    /// `3d`, an axis key (`ip`), or two (`lr_la`).
    mode: String,
    jitter: bool,
    labels: bool,
    selected: Option<String>,
    /// The 3D camera's eye from a shared link, used when a 3D plot is first drawn.
    camera: Option<[f64; 3]>,
    /// No result yet: draw the empty axes without "no guests".
    loading: bool,
}

/// The axes a guest must have a value on to appear in a view.
fn axes_of(mode: &str) -> Vec<&'static str> {
    if mode == "3d" {
        return vec!["lr", "la", "ki"];
    }
    mode.split('_').map(|k| axis(k).key).collect()
}

fn values(p: &MapPoint) -> [(&'static str, Option<f64>); 5] {
    [
        ("lr", p.lr),
        ("la", p.la),
        ("ki", p.ki),
        ("ip", p.ip),
        ("ur", p.ur),
    ]
}

fn hover_for(p: &MapPoint, shown: &[&str]) -> String {
    let mut lines: Vec<String> = values(p)
        .into_iter()
        .filter(|(k, v)| v.is_some() || !axis(k).optional || shown.contains(k))
        .map(|(k, v)| {
            let value = match v {
                Some(v) => format!("{} ({})", signed(v), axis_word(k, v)),
                None if shown.contains(&k) => "unbekannt, hier bei 0".to_string(),
                None => "—".to_string(),
            };
            format!("{}: {value}", axis(k).name)
        })
        .collect();
    lines.push(format!(
        "Konfidenz: {}",
        conf_label(p.confidence.as_deref())
    ));
    lines.join("<br>")
}

fn plot_point(p: &MapPoint, shown: &[&str]) -> PlotPoint {
    let known = values(p);
    PlotPoint {
        id: p.key.clone(),
        name: p.name.clone(),
        x: p.lr.unwrap_or(0.0),
        y: p.la.unwrap_or(0.0),
        z: p.ki.unwrap_or(0.0),
        v: known.into_iter().collect(),
        conf: conf_label(p.confidence.as_deref()),
        hover: hover_for(p, shown),
        open: known.iter().any(|(k, v)| v.is_none() && shown.contains(k)),
    }
}

fn render_cloud(el: &web_sys::HtmlDivElement, points: &[PlotPoint], opts: &Opts) {
    let Some(win) = web_sys::window() else { return };
    let Ok(f) = js_sys::Reflect::get(&win, &JsValue::from_str("rzCloudRender")) else {
        return;
    };
    let Ok(f) = f.dyn_into::<js_sys::Function>() else {
        return;
    };
    let points = serde_json::to_string(points).unwrap_or_else(|_| "[]".into());
    let opts = serde_json::to_string(opts).unwrap_or_else(|_| "{}".into());
    let _ = f.call3(
        &JsValue::NULL,
        el.as_ref(),
        &JsValue::from_str(&points),
        &JsValue::from_str(&opts),
    );
}

/// Frees a plot that is about to leave the page.
fn purge_cloud(el: &web_sys::HtmlDivElement) {
    let f = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &JsValue::from_str("rzCloudPurge")).ok())
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(f) = f {
        let _ = f.call1(&JsValue::NULL, el.as_ref());
    }
}

fn truncate(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// A labelled choice of one of the five axes.
fn axis_select(
    label: &'static str,
    value: RwSignal<&'static str>,
    set: impl Fn(&'static str) + 'static,
) -> impl IntoView {
    view! {
        <label class="axis-select">
            <span>{label}</span>
            <select on:change=move |ev| set(axis(&event_target_value(&ev)).key)>
                {AXES.iter().map(|a| view! {
                    <option value=a.key selected=move || value.get() == a.key>{a.name}</option>
                }).collect_view()}
            </select>
        </label>
    }
}

fn guest_row(g: Guest, selection: RwSignal<Option<String>>, mode: Memo<String>) -> impl IntoView {
    let role = truncate(g.identity.as_deref().unwrap_or(""), 68);
    let pill = move |key: &'static str, v: Option<f64>| {
        v.map(|v| view! { <span class="ax-pill" title=axis(key).name>{axis_pill(key, v)}</span> })
    };
    let rated = g.lr.or(g.la).or(g.ki).is_some();
    let key = g.key;
    view! {
        <button class="guest-row" class:on-map=g.on_map on:click=move |_| selection.set(Some(key.clone()))>
            <div class="guest-row-top">
                <span class=format!("dot dot-{}", conf_label(g.confidence.as_deref()))></span>
                <span class="guest-name">{g.name}</span>
                <span class="guest-axes">
                    {pill("lr", g.lr)}
                    {pill("la", g.la)}
                    {pill("ki", g.ki)}
                    {move || mode.with(|m| axes_of(m).contains(&"ip")).then(|| pill("ip", g.ip))}
                    {move || mode.with(|m| axes_of(m).contains(&"ur")).then(|| pill("ur", g.ur))}
                    {(!rated).then(|| view! { <span class="ax-pill muted-pill">"n. e."</span> })}
                </span>
            </div>
            {(!role.is_empty()).then(|| view! { <div class="guest-role">{role}</div> })}
        </button>
    }
}

fn rows<T: Clone + Send + Sync + 'static>(live: Live<Vec<T>>) -> Vec<T> {
    live.get().and_then(Result::ok).unwrap_or_default()
}

#[component]
pub fn Viewer(
    /// Key and name of the podcast.
    podcast: String,
    name: String,
) -> impl IntoView {
    let kb = expect_context::<Kb>();
    let selected = expect_context::<Selection>().0;
    let podcasts = expect_context::<Live<Vec<Podcast>>>();
    let view = expect_context::<MapView>();
    let (start_search, start_conf, start_status, start_person) = read_params(view);
    selected.set(start_person);
    let search = RwSignal::new(start_search.clone());
    let conf = RwSignal::new(start_conf);
    let status = RwSignal::new(start_status);
    let MapView {
        kind,
        x_axis,
        y_axis,
        one_axis,
        jitter,
        labels,
        unknown,
        camera,
    } = view;
    let mode = Memo::new(move |_| match kind.get() {
        "3d" => "3d".to_string(),
        "1d" => one_axis.get().to_string(),
        _ => format!("{}_{}", x_axis.get(), y_axis.get()),
    });
    // A plane with Israel/Palestine or Ukraine/Russia on it.
    let topic_view =
        move || kind.get() == "2d" && mode.with(|m| axes_of(m).iter().any(|k| axis(k).optional));
    // Choosing the axis the other select shows swaps the two.
    let set_x = move |k: &'static str| {
        if k == y_axis.get_untracked() {
            y_axis.set(x_axis.get_untracked());
        }
        x_axis.set(k);
    };
    let set_y = move |k: &'static str| {
        if k == x_axis.get_untracked() {
            x_axis.set(y_axis.get_untracked());
        }
        y_axis.set(k);
    };

    let has_active_filter = Memo::new(move |_| {
        !search.get().trim().is_empty() || conf.get() != [true; 4] || status.get() != [true; 2]
    });

    let key = podcast.clone();
    let filter = Memo::new(move |_| {
        let search = search.get();
        let chosen = |names: &[&'static str], on: &[bool]| {
            on.contains(&false).then(|| {
                names
                    .iter()
                    .zip(on)
                    .filter(|(_, on)| **on)
                    .map(|(n, _)| *n)
                    .collect::<Vec<_>>()
            })
        };
        Filter {
            podcast: key.clone(),
            axes: mode.with(|m| axes_of(m)),
            optional_only: unknown.get() && kind.get() == "2d",
            topics: topics_matching(&search),
            search,
            confidences: chosen(&CONFIDENCES, &conf.get()),
            statuses: chosen(&STATUSES, &status.get()),
        }
    });
    // Only the search looks at the stances, which load last.
    let ready = move || {
        if filter.with(|f| f.search.trim().is_empty()) {
            kb.maps_ready.get()
        } else {
            kb.ready.get()
        }
    };
    let points: Live<Vec<MapPoint>> =
        kb.live_when(ready, move || queries::map_points(&filter.get()));
    let guests: Live<Vec<Guest>> = kb.live_when(ready, move || queries::guest_list(&filter.get()));
    let key = podcast.clone();
    let counts: Live<Vec<FilterCount>> = kb.live_when(
        move || kb.maps_ready.get(),
        move || queries::filter_counts(&key),
    );
    // `None` until the counts are in.
    let count = move |pick: &dyn Fn(&FilterCount) -> bool| -> Option<usize> {
        let all = counts.get()?.ok()?;
        Some(all.iter().filter(|c| pick(c)).map(|c| c.n).sum())
    };

    let cloud_ref = NodeRef::<leptos::html::Div>::new();
    // Kept separately: the node reference is already gone when the page is cleaned up.
    let drawn = StoredValue::new_local(None::<web_sys::HtmlDivElement>);
    on_cleanup(move || {
        if let Some(Some(el)) = drawn.try_get_value() {
            purge_cloud(&el);
        }
    });
    Effect::new(move |_| {
        let shown = mode.with(|m| axes_of(m));
        let plot: Vec<PlotPoint> = rows(points).iter().map(|p| plot_point(p, &shown)).collect();
        let opts = Opts {
            mode: mode.get(),
            jitter: jitter.get(),
            labels: labels.get(),
            selected: selected.get(),
            camera: camera.get_untracked(),
            loading: points.with(Option::is_none),
        };
        if let Some(el) = cloud_ref.get() {
            render_cloud(&el, &plot, &opts);
            drawn.set_value(Some(el));
        }
    });

    // The address always describes what is on screen.
    Effect::new(move |_| {
        let shared = Shared {
            kind: kind.get(),
            x: x_axis.get(),
            y: y_axis.get(),
            one: one_axis.get(),
            jitter: jitter.get(),
            labels: labels.get(),
            unknown: unknown.get(),
            camera: camera.get(),
            search: search.get(),
            conf: conf.get(),
            status: status.get(),
            person: selected.get(),
        };
        crate::router::replace_params(&share_params(&shared));
    });
    // In one column the list and dossier sit below the map: bring a chosen person into view.
    let inspector = NodeRef::<leptos::html::Aside>::new();
    Effect::new(move |first: Option<()>| {
        let chosen = selected.get().is_some();
        let narrow = web_sys::window()
            .and_then(|w| w.inner_width().ok())
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w <= 1120.0);
        if chosen
            && narrow
            && first.is_some()
            && let Some(el) = inspector.get_untracked()
        {
            el.scroll_into_view_with_bool(true);
        }
    });

    let set_search = debounce(Duration::from_millis(180), move |text: String| {
        let _ = search.try_set(text);
    });
    let search_box = NodeRef::<leptos::html::Input>::new();
    let reset_filters = move |_| {
        if let Some(el) = search_box.get() {
            el.set_value("");
        }
        search.set(String::new());
        conf.set([true; 4]);
        status.set([true; 2]);
    };

    let key = podcast.clone();
    let about = Memo::new(move |_| rows(podcasts).into_iter().find(|p| p.key == key));
    let map_error = move || points.get().and_then(Result::err);

    view! {
        <section class="viewer-page">
            <div class="page-head compact">
                <h1>{name}</h1>
                <p class="lede">
                    {move || about.get().map(|p| {
                        let period = p.period();
                        let n = p.hosts.len();
                        view! {
                            {format!("{} Gäste in {} Folgen ({period}), eingeordnet auf drei Kernachsen, wo belegbar auch zu Israel/Palästina und Ukraine/Russland. ", p.guests, p.episodes)}
                            {if n == 1 { "Host: " } else { "Hosts: " }}
                            {p.hosts.into_iter().enumerate().map(|(i, h)| view! {
                                {(i > 0).then_some(", ")}
                                <a href=href(&Route::Person(h.key))>{h.name}</a>
                            }).collect_view()}
                        }
                    })}
                </p>
            </div>

            <div class="toolbar panel">
                <div class="search-wrap">
                    <input
                        type="search"
                        placeholder="Name, Rolle, Partei …"
                        value=start_search
                        node_ref=search_box
                        on:input={
                            let mut set_search = set_search;
                            move |ev| set_search(event_target_value(&ev))
                        }
                    />
                </div>
                <div class="filter-group" role="group" aria-label="Konfidenz filtern">
                    <span class="group-label">"Konfidenz"</span>
                    {CONFIDENCES.into_iter().zip(CONF_NAMES).enumerate().map(|(i, (key, label))| view! {
                        <button
                            class="pill-toggle"
                            class:on=move || conf.get()[i]
                            on:click=move |_| conf.update(|c| c[i] = !c[i])
                        >
                            <span class=format!("dot dot-{key}")></span>
                            <span>{label}</span>
                            <b>{move || count(&|c| c.confidence == key)}</b>
                        </button>
                    }).collect_view()}
                </div>
                <div class="filter-group" role="group" aria-label="Status filtern">
                    <span class="group-label">"Status"</span>
                    {STATUSES.into_iter().enumerate().map(|(i, label)| view! {
                        <button
                            class="pill-toggle"
                            class:on=move || status.get()[i]
                            on:click=move |_| status.update(|s| s[i] = !s[i])
                        >
                            <span>{label}</span>
                            <b>{move || count(&|c| c.status == label)}</b>
                        </button>
                    }).collect_view()}
                </div>
                {move || has_active_filter.get().then(|| view! {
                    <button class="reset-btn" on:click=reset_filters>"Zurücksetzen"</button>
                })}
            </div>

            <div class="workspace-grid">
                <div class="panel chart-panel">
                    <div class="chart-bar">
                        <div class="view-pick">
                            <div class="mode-tabs" role="tablist" aria-label="Darstellung wählen">
                                {KINDS.into_iter().map(|(id, label, title)| view! {
                                    <button
                                        class="mode-tab"
                                        class:active=move || kind.get() == id
                                        title=title
                                        on:click=move |_| kind.set(id)
                                    >
                                        {label}
                                    </button>
                                }).collect_view()}
                            </div>
                            {move || match kind.get() {
                                "2d" => view! {
                                    {axis_select("waagerecht", x_axis, set_x)}
                                    {axis_select("senkrecht", y_axis, set_y)}
                                }.into_any(),
                                "1d" => axis_select("Achse", one_axis, move |k| one_axis.set(k)).into_any(),
                                _ => view! { <span class="small muted">"Links–Rechts · Liberal–Autoritär · Kollektiv–Individualistisch"</span> }.into_any(),
                            }}
                        </div>
                        <div class="chart-controls">
                            <button
                                class="mini-toggle"
                                class:on=move || labels.get()
                                title="Nachnamen an den Punkten anzeigen"
                                on:click=move |_| labels.update(|b| *b = !*b)
                            >
                                "Namen"
                            </button>
                            <button
                                class="mini-toggle"
                                class:on=move || jitter.get()
                                disabled=move || kind.get() == "1d"
                                title="Punkte auf derselben Koordinate ringförmig entzerren"
                                on:click=move |_| jitter.update(|b| *b = !*b)
                            >
                                "Entzerren"
                            </button>
                            <button
                                class="mini-toggle"
                                class:on=move || unknown.get()
                                disabled=move || !topic_view()
                                title="In Ansichten mit Israel/Palästina oder Ukraine/Russland auch zeigen, wer auf der anderen Achse keinen Wert hat; er steht dort auf 0 (hohler Punkt)"
                                on:click=move |_| unknown.update(|b| *b = !*b)
                            >
                                "Unbekannte auf 0"
                            </button>
                            <span class="chart-count">
                                {move || points.get().and_then(Result::ok).map(|p| {
                                    let unit = if mode.get() == "3d" { "im 3D-Raum" } else { "auf Karte" };
                                    format!("{} {unit}", p.len())
                                })}
                            </span>
                        </div>
                    </div>

                    <div class="cloud-wrap">
                        <div id="cloud" class="cloud" node_ref=cloud_ref></div>
                        {move || points.with(Option::is_none).then(|| view! { <LoadSteps /> })}
                    </div>

                    <div class="chart-foot small muted">
                        <span>
                            {move || {
                                let m = mode.get();
                                let optional = axes_of(&m).iter().any(|k| axis(k).optional);
                                match (kind.get(), optional) {
                                    ("3d", _) => "Ziehen = drehen · Mausrad = zoomen · Punkt anklicken = Dossier.",
                                    ("1d", true) => "Nur wo eine Position erfasst ist, einige Werte sind vorläufig · Die Höhe hat keine Bedeutung · Konfidenz gilt nur für die Kernachsen.",
                                    ("1d", false) => "Die Höhe hat keine Bedeutung, sie hält nur die Namen auseinander · Punkt anklicken = Dossier.",
                                    ("2d", true) if unknown.get() => "Hohler Punkt = ein Wert ist unbekannt und steht auf 0 · Punkt anklicken = Dossier · Konfidenz gilt nur für die Kernachsen.",
                                    (_, true) => "Nur wo beide Werte erfasst sind, einige Werte sind vorläufig · Konfidenz gilt nur für die Kernachsen.",
                                    _ => "Punkt anklicken = Dossier · 0 = Mitte · fehlende Werte erscheinen nicht auf der Karte.",
                                }
                            }}
                        </span>
                        <span class="foot-note">
                            {move || {
                                let off = rows(guests).iter().filter(|g| !g.on_map).count();
                                (off > 0).then(|| format!("{off} weitere Treffer in der Liste · "))
                            }}
                            <a
                                href=move || href(&Route::Notebook(Some(queries::map_points(&filter.get()))))
                                title="Die Abfrage hinter dieser Karte im Notizbuch öffnen"
                            >
                                "Abfrage ansehen"
                            </a>
                        </span>
                    </div>
                    {move || map_error().map(|e| view! { <p class="error">{e}</p> })}
                </div>

                <aside class="panel inspector-panel" class:showing=move || selected.with(Option::is_some) node_ref=inspector>
                    {move || match selected.get() {
                        Some(key) => view! {
                            <div class="inspector-nav">
                                <button class="back-btn" on:click=move |_| selected.set(None)>
                                    {move || format!("← Alle Gäste ({})", rows(guests).len())}
                                </button>
                                <a class="ext-link" href=href(&Route::Person(key.clone()))>"Eigene Seite ↗"</a>
                            </div>
                            <div class="inspector-body"><PersonDossier key /></div>
                        }.into_any(),
                        None => view! {
                            <div class="list-head">
                                <div>
                                    <h2>"Gäste"</h2>
                                    <p class="small muted">"Punkt oder Eintrag anklicken für Begründung & Quellen."</p>
                                </div>
                                <span class="list-count">
                                    {move || guests.get().and_then(Result::ok).zip(count(&|_| true)).map(|(g, all)| format!("{} / {all}", g.len()))}
                                </span>
                            </div>
                            <div class="guest-list">
                                {move || match guests.get() {
                                    None => view! { <p class="loading small">"Die Gästeliste erscheint, sobald die Datenbank bereit ist."</p> }.into_any(),
                                    Some(Err(e)) => view! { <p class="error">{e}</p> }.into_any(),
                                    Some(Ok(g)) if g.is_empty() => view! { <p class="empty-state small muted">"Keine Gäste für diese Filter."</p> }.into_any(),
                                    Some(Ok(g)) => g.into_iter().map(|g| guest_row(g, selected, mode)).collect_view().into_any(),
                                }}
                            </div>
                        }.into_any(),
                    }}
                </aside>
            </div>
        </section>
    }
}
