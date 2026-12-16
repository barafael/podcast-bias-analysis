//! The page of one person, linkable as `#/person/<key>`.

use leptos::prelude::*;

use crate::dossier::PersonDossier;

#[component]
pub fn PersonPage(key: String) -> impl IntoView {
    view! {
        <article class="person-page">
            <div class="panel person-card"><PersonDossier key full=true /></div>
        </article>
    }
}
