//! Hash routes: each view is a shareable link, the site stays static hosting.
//! `#/` (first podcast), `#/<podcast>`, `#/person/<key>`, `#/notebook?q=…`, `#/about`.
//! Older links `#/<podcast>/person/<key>` lead to the one page of that person.
//! A map's view (axes, filters, selection, camera) follows the path as `?key=value&…`, see
//! `viewer::share_params`, so copying the address shares exactly what is on screen.

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// A podcast's map; `None` is the first podcast.
    Podcast(Option<String>),
    Person(String),
    Notebook(Option<String>),
    About,
}

fn decode(s: &str) -> String {
    js_sys::decode_uri_component(s)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| s.to_string())
}

fn encode(s: &str) -> String {
    js_sys::encode_uri_component(s).into()
}

/// Person keys that are safe to use in a SurrealQL record ID.
pub fn valid_key(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse(hash: &str) -> Route {
    let h = hash.trim_start_matches('#').trim_start_matches('/');
    let (path, query) = h.split_once('?').unwrap_or((h, ""));
    let parts: Vec<String> = path
        .split('/')
        .filter(|p| !p.is_empty())
        .map(decode)
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    match parts[..] {
        ["person", key] | [_, "person", key] if valid_key(key) => Route::Person(key.to_string()),
        ["notebook"] => Route::Notebook(query.strip_prefix("q=").map(decode)),
        ["about"] => Route::About,
        [podcast] if podcast != "person" && valid_key(podcast) => {
            Route::Podcast(Some(podcast.to_string()))
        }
        _ => Route::Podcast(None),
    }
}

pub fn href(r: &Route) -> String {
    match r {
        Route::Podcast(None) => "#/".into(),
        Route::Podcast(Some(k)) => format!("#/{}", encode(k)),
        Route::Person(k) => format!("#/person/{}", encode(k)),
        Route::Notebook(None) => "#/notebook".into(),
        Route::Notebook(Some(q)) => format!("#/notebook?q={}", encode(q)),
        Route::About => "#/about".into(),
    }
}

fn current_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

/// The route in the address bar. A person's older links are rewritten to the current form.
fn current() -> Route {
    let hash = current_hash();
    let route = parse(&hash);
    if matches!(route, Route::Person(_)) && hash != href(&route) {
        replace(&route);
    }
    route
}

/// The current route, kept in sync with `hashchange`.
#[derive(Clone, Copy)]
pub struct Router(pub RwSignal<Route>);

impl Router {
    pub fn start() -> Router {
        let route = RwSignal::new(current());
        let on_change = Closure::<dyn FnMut()>::new(move || {
            route.set(current());
            if let Some(w) = web_sys::window() {
                w.scroll_to_with_x_and_y(0.0, 0.0);
            }
        });
        if let Some(w) = web_sys::window() {
            let _ = w
                .add_event_listener_with_callback("hashchange", on_change.as_ref().unchecked_ref());
        }
        on_change.forget();
        Router(route)
    }
}

/// The `key=value` pairs after `?` in the address, decoded.
pub fn params() -> Vec<(String, String)> {
    let hash = current_hash();
    let Some((_, query)) = hash.split_once('?') else {
        return Vec::new();
    };
    query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

/// Replace what follows `?` in the address, keeping the path; no navigation, no history entry.
pub fn replace_params(pairs: &[(&str, String)]) {
    let hash = current_hash();
    let path = hash.split_once('?').map_or(hash.as_str(), |(p, _)| p);
    let path = if path.is_empty() { "#/" } else { path };
    let query: Vec<String> = pairs
        .iter()
        // Commas stay readable (`konfidenz=hoch,mittel`); they mean nothing in a hash.
        .map(|(k, v)| format!("{}={}", encode(k), encode(v).replace("%2C", ",")))
        .collect();
    let url = if query.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", query.join("&"))
    };
    if url == hash {
        return;
    }
    if let Some(w) = web_sys::window() {
        let _ = w
            .history()
            .and_then(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(&url)));
    }
}

/// Update the URL without navigation or a history entry.
pub fn replace(r: &Route) {
    if let Some(w) = web_sys::window() {
        let _ = w
            .history()
            .and_then(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(&href(r))));
    }
}
