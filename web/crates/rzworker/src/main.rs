//! The corpus worker: fills an in-memory SurrealDB with the dataset that `rzworker_loader.js`
//! downloads and answers read-only queries. Messages are JSON strings: a [`Request`] in, a
//! [`Reply`] out (see rzcore).

use std::cell::RefCell;
use std::rc::Rc;

use rzcore::{Kb, QueryResult, Reply, Request, Source};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};

thread_local! {
    static KB: RefCell<Option<Rc<Kb>>> = const { RefCell::new(None) };
}

fn scope() -> DedicatedWorkerGlobalScope {
    js_sys::global().unchecked_into()
}

fn post(reply: &Reply) {
    let json = serde_json::to_string(reply).expect("replies serialise");
    let _ = scope().post_message(&JsValue::from_str(&json));
}

#[wasm_bindgen]
extern "C" {
    /// Text of a dataset file, downloaded by `rzworker_loader.js` alongside the engine.
    #[wasm_bindgen(js_name = rzFile, catch)]
    async fn rz_file(path: &str) -> Result<JsValue, JsValue>;
    /// Resolves after the messages that are already waiting have been handled.
    #[wasm_bindgen(js_name = rzPause)]
    async fn rz_pause();
}

struct Files;

impl Source for Files {
    async fn text(&self, path: &str) -> Result<String, String> {
        match rz_file(path).await {
            Ok(text) => text.as_string().ok_or_else(|| format!("{path}: not text")),
            Err(e) => Err(e
                .dyn_ref::<js_sys::Error>()
                .map_or_else(|| format!("{path}: {e:?}"), |e| String::from(e.message()))),
        }
    }

    async fn pause(&self) {
        rz_pause().await;
    }
}

async fn boot() {
    let t0 = js_sys::Date::now();
    let result = async {
        let (kb, loader) = Kb::open().await?;
        KB.with(|k| *k.borrow_mut() = Some(Rc::new(kb)));
        loader.load(&Files, |p| post(&Reply::Progress(p))).await
    }
    .await;
    post(&match result {
        Ok((manifest, tables)) => Reply::Ready {
            manifest,
            tables,
            ms: js_sys::Date::now() - t0,
        },
        Err(e) => Reply::Failed {
            error: e.to_string(),
        },
    });
}

fn main() {
    console_error_panic_hook::set_once();
    let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(|ev: MessageEvent| {
        let Some(text) = ev.data().as_string() else {
            return;
        };
        let Ok(req) = serde_json::from_str::<Request>(&text) else {
            return;
        };
        spawn_local(async move {
            let result = match KB.with(|k| k.borrow().clone()) {
                Some(kb) => kb.query(&req.query).await,
                None => QueryResult::loading(),
            };
            post(&Reply::Result { id: req.id, result });
        });
    });
    scope().set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();
    spawn_local(boot());
}
