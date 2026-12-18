//! What the visitor sees while the database starts: each step with its own progress.

use std::time::Duration;

use leptos::prelude::*;
use rzcore::{Phase, Progress};

use crate::kb::{Kb, Status, now};

const STEPS: [(Phase, &str); 5] = [
    (Phase::Engine, "Datenbank-Engine laden"),
    (Phase::Start, "Engine starten"),
    (Phase::Data, "Datensatz laden"),
    (Phase::Records, "Datensätze einlesen"),
    (Phase::Details, "Positionen und Werke einlesen"),
];

fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1e6).replace('.', ",")
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// `12,4 / 26,5 MB`, `2.100 / 6.510`
fn amount(p: &Progress) -> String {
    match p.phase {
        Phase::Engine if p.cached => "aus dem Browser-Speicher".into(),
        Phase::Engine | Phase::Data if p.total > 0 => {
            format!("{} / {} MB", megabytes(p.done), megabytes(p.total))
        }
        Phase::Engine | Phase::Data if p.done > 0 => format!("{} MB", megabytes(p.done)),
        Phase::Records | Phase::Details => {
            format!("{} / {}", thousands(p.done), thousands(p.total))
        }
        _ => String::new(),
    }
}

fn fraction(p: &Progress) -> Option<f64> {
    (p.total > 0).then(|| (p.done as f64 / p.total as f64).min(1.0))
}

fn bar(value: Option<f64>) -> AnyView {
    match value {
        Some(v) => {
            view! { <progress max="100" value=format!("{:.0}", v * 100.0)></progress> }.into_any()
        }
        None => view! { <progress></progress> }.into_any(),
    }
}

/// The compact line in the page header.
#[component]
pub fn LoadStatus() -> impl IntoView {
    let kb = expect_context::<Kb>();
    move || {
        match kb.status.get() {
        Status::Loading(p) => {
            let i = STEPS
                .iter()
                .position(|(phase, _)| *phase == p.phase)
                .unwrap_or(0);
            view! {
                <div class="status loading">
                    <span>{format!("{} ({}/{})", STEPS[i].1, i + 1, STEPS.len())}</span>
                    {bar(fraction(&p))}
                </div>
            }
            .into_any()
        }
        Status::Ready { records, ms } => view! {
            <div class="status ready">
                {format!("{} Datensätze · {} s", thousands(records), format!("{:.1}", ms / 1000.0).replace('.', ","))}
            </div>
        }
        .into_any(),
        Status::Failed { .. } => {
            view! { <div class="status failed">"Laden fehlgeschlagen"</div> }.into_any()
        }
    }
    }
}

/// The step list shown in place of results until the database answers.
#[component]
pub fn LoadSteps() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let seconds = RwSignal::new(0.0);
    let timer = set_interval_with_handle(
        move || {
            if matches!(kb.status.get_untracked(), Status::Loading(_)) {
                let _ = seconds.try_set((now() - kb.started.get_untracked()) / 1000.0);
            }
        },
        Duration::from_millis(200),
    );
    on_cleanup(move || {
        if let Ok(t) = timer {
            t.clear();
        }
    });

    view! {
        <div class="load-steps" role="status">
            <ol>
                {STEPS.into_iter().map(|(phase, label)| {
                    let state = move || match kb.status.get() {
                        Status::Ready { .. } => "done",
                        Status::Loading(p) if p.phase == phase => "active",
                        Status::Failed { phase: at, .. } if at == phase => "failed",
                        Status::Loading(Progress { phase: at, .. }) | Status::Failed { phase: at, .. } => {
                            if at > phase { "done" } else { "waiting" }
                        }
                    };
                    let current = move || match kb.status.get() {
                        Status::Loading(p) if p.phase == phase => Some(p),
                        _ => None,
                    };
                    view! {
                        <li class=state>
                            <div class="step-line">
                                <span>{label}</span>
                                <span class="step-amount">{move || current().map(|p| amount(&p))}</span>
                            </div>
                            {move || current().map(|p| bar(fraction(&p)))}
                        </li>
                    }
                }).collect_view()}
            </ol>
            {move || match kb.status.get() {
                Status::Failed { error, .. } => view! {
                    <p class="error">{error}</p>
                    <button class="reset-btn" on:click=move |_| kb.retry()>"Erneut versuchen"</button>
                }.into_any(),
                Status::Ready { .. } => view! { <p class="small muted">"Abfrage läuft …"</p> }.into_any(),
                Status::Loading(_) => view! {
                    <p class="small muted">
                        {move || format!("{:.0} s", seconds.get())}
                        " · Die Datenbank läuft vollständig in deinem Browser. Beim nächsten Besuch geht es schneller."
                    </p>
                }.into_any(),
            }}
        </div>
    }
}
