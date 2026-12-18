//! Client for the corpus worker (crates/rzworker): starts it, tracks loading, and runs the queries
//! behind every page.

use std::cell::RefCell;
use std::collections::HashMap;

use futures::channel::oneshot;
use leptos::prelude::*;
use leptos::task::spawn_local;
pub use rzcore::QueryResult;
use rzcore::{Manifest, Phase, Progress, Reply, Request};
use serde::de::DeserializeOwned;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{MessageEvent, Worker};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Loading(Progress),
    Ready { records: u64, ms: f64 },
    Failed { phase: Phase, error: String },
}

#[derive(Clone, Copy)]
pub struct Kb {
    pub status: RwSignal<Status>,
    /// Whether the corpus is loaded completely.
    pub ready: Memo<bool>,
    /// Whether the maps' queries work already; only `Phase::Details` may be missing.
    pub maps_ready: Memo<bool>,
    /// `performance.now()` when loading began: 0 for the page's own start.
    pub started: RwSignal<f64>,
}

struct Inner {
    worker: Worker,
    next_id: u64,
    pending: HashMap<u64, oneshot::Sender<QueryResult>>,
    /// Kept alive as long as the worker.
    _onmessage: Closure<dyn FnMut(MessageEvent)>,
    _onerror: Closure<dyn FnMut(web_sys::Event)>,
}

/// What a page shows of a query: nothing yet, its rows, or an error.
pub type Live<T> = RwSignal<Option<Result<T, String>>>;

/// Set by web/build.sh (hash of dataset and engine); "dev" for local builds.
pub const BUILD: &str = match option_env!("RZ_BUILD") {
    Some(b) => b,
    None => "dev",
};

thread_local! {
    static INNER: RefCell<Option<Inner>> = const { RefCell::new(None) };
}

pub fn now() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// Podcast list and dates for the navigation, available long before the database.
pub async fn fetch_manifest() -> Result<Manifest, String> {
    let win = web_sys::window().ok_or_else(|| "kein Browser-Fenster".to_string())?;
    let url = format!("./data/manifest.json?v={BUILD}");
    let text = rzcore::web::response_text(win.fetch_with_str(&url), "manifest.json").await?;
    serde_json::from_str(&text).map_err(|e| format!("manifest.json: {e}"))
}

/// The worker started by index.html, with the messages it has sent so far.
fn early_worker() -> Option<(Worker, Vec<String>)> {
    let win = web_sys::window()?;
    let take = |name: &str| {
        let value = js_sys::Reflect::get(&win, &JsValue::from_str(name)).ok()?;
        js_sys::Reflect::delete_property(&win, &JsValue::from_str(name)).ok()?;
        Some(value)
    };
    let worker = take("rzWorker")?.dyn_into::<Worker>().ok()?;
    let messages = take("rzMessages")?.dyn_into::<js_sys::Array>().ok()?;
    Some((
        worker,
        messages.iter().filter_map(|m| m.as_string()).collect(),
    ))
}

impl Kb {
    /// Starts the worker right away: every page needs the database.
    pub fn start() -> Kb {
        let status = RwSignal::new(Status::Loading(Progress::new(Phase::Engine, 0, 0)));
        let kb = Kb {
            status,
            ready: Memo::new(move |_| status.with(|s| matches!(s, Status::Ready { .. }))),
            maps_ready: Memo::new(move |_| {
                status.with(|s| match s {
                    Status::Ready { .. } => true,
                    Status::Loading(p) => p.phase == Phase::Details,
                    Status::Failed { .. } => false,
                })
            }),
            started: RwSignal::new(0.0),
        };
        kb.spawn_worker(early_worker());
        kb
    }

    /// Starts over after a failure.
    pub fn retry(&self) {
        if let Some(old) = INNER.with(|i| i.borrow_mut().take()) {
            old.worker.set_onmessage(None);
            old.worker.set_onerror(None);
            old.worker.terminate();
        }
        self.started.set(now());
        self.status
            .set(Status::Loading(Progress::new(Phase::Engine, 0, 0)));
        self.spawn_worker(None);
    }

    /// Reports an error against the step that was running.
    fn fail(&self, error: String) {
        let phase = match self.status.get_untracked() {
            Status::Loading(p) => p.phase,
            Status::Failed { .. } => return,
            Status::Ready { .. } => Phase::Details,
        };
        self.status.set(Status::Failed { phase, error });
    }

    /// Listens to the worker that the page has already started, or starts one.
    fn spawn_worker(&self, early: Option<(Worker, Vec<String>)>) {
        let kb = *self;
        let (worker, missed) = match early {
            Some(early) => early,
            None => match Worker::new(&format!("./rzworker_loader.js?v={BUILD}")) {
                Ok(w) => (w, vec![]),
                Err(e) => return kb.fail(format!("Datenbank-Worker startet nicht: {e:?}")),
            },
        };
        let receive = move |text: &str| match serde_json::from_str::<Reply>(text) {
            Err(e) => kb.fail(format!("ungültige Antwort vom Worker: {e}")),
            Ok(Reply::Progress(p)) => kb.status.set(Status::Loading(p)),
            Ok(Reply::Ready { tables, .. }) => kb.status.set(Status::Ready {
                records: tables.values().sum(),
                ms: now() - kb.started.get_untracked(),
            }),
            Ok(Reply::Failed { error }) => kb.fail(error),
            Ok(Reply::Result { id, result }) => {
                let tx = INNER.with(|i| i.borrow_mut().as_mut()?.pending.remove(&id));
                if let Some(tx) = tx {
                    let _ = tx.send(result);
                }
            }
        };
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |ev: MessageEvent| {
            if let Some(text) = ev.data().as_string() {
                receive(&text);
            }
        });
        let onerror = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            let message = js_sys::Reflect::get(&ev, &JsValue::from_str("message"))
                .ok()
                .and_then(|m| m.as_string())
                .unwrap_or_else(|| "Datei nicht erreichbar".into());
            kb.fail(message);
        });
        worker.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        worker.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        INNER.with(|i| {
            *i.borrow_mut() = Some(Inner {
                worker,
                next_id: 1,
                pending: HashMap::new(),
                _onmessage: onmessage,
                _onerror: onerror,
            })
        });
        for text in missed {
            receive(&text);
        }
    }

    pub async fn query(&self, q: String) -> QueryResult {
        let rx = INNER.with(|i| {
            let mut i = i.borrow_mut();
            let inner = i.as_mut()?;
            let id = inner.next_id;
            inner.next_id += 1;
            let (tx, rx) = oneshot::channel();
            inner.pending.insert(id, tx);
            let msg = serde_json::to_string(&Request { id, query: q }).ok()?;
            inner.worker.post_message(&JsValue::from_str(&msg)).ok()?;
            Some(rx)
        });
        match rx {
            Some(rx) => rx
                .await
                .unwrap_or_else(|_| QueryResult::failed("der Worker wurde beendet")),
            None => QueryResult::failed("der Worker läuft nicht"),
        }
    }

    /// Runs `sql` once the database is up and again whenever it changes. The previous rows stay
    /// until the new ones arrive; replies overtaken by a newer query are dropped.
    pub fn live<T>(&self, sql: impl Fn() -> String + Send + Sync + 'static) -> Live<T>
    where
        T: DeserializeOwned + Send + Sync + 'static,
    {
        let ready = self.ready;
        self.live_when(move || ready.get(), sql)
    }

    /// Like [`Kb::live`], but runs as soon as `ready` says so.
    pub fn live_when<T>(
        &self,
        ready: impl Fn() -> bool + 'static,
        sql: impl Fn() -> String + Send + Sync + 'static,
    ) -> Live<T>
    where
        T: DeserializeOwned + Send + Sync + 'static,
    {
        let kb = *self;
        let out: Live<T> = RwSignal::new(None);
        let sql = Memo::new(move |_| sql());
        let latest = StoredValue::new(0u64);
        Effect::new(move |_| {
            let q = sql.get();
            if !ready() {
                return;
            }
            let turn = latest.get_value() + 1;
            latest.set_value(turn);
            spawn_local(async move {
                let rows = kb.query(q).await.into_last().and_then(|v| {
                    serde_json::from_value(v).map_err(|e| format!("unerwartetes Ergebnis: {e}"))
                });
                // The page may be gone by now.
                if latest.try_get_value() == Some(turn) {
                    let _ = out.try_set(Some(rows));
                }
            });
        });
        out
    }
}
