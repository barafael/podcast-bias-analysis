//! Eine Personenseite mit vollständigem Dossier, verlinkbar als `#/person/<key>` bzw.
//! `#/ungeskriptet/person/<key>`. Fällt automatisch auf den jeweils anderen Podcast-Datensatz
//! zurück, damit alle `person:<key>`-Links aus dem gemeinsamen Notizbuch funktionieren.

use leptos::prelude::*;

use crate::dossier::Dossier;
use crate::router::{Route, href};
use crate::{BundleTriggers, Podcast, UngeskriptetData, ViewerData};

#[component]
pub fn PersonPage(slug: String, #[prop(default = Podcast::Ronzheimer)] podcast: Podcast) -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let triggers = expect_context::<BundleTriggers>();

    let slug_for_effect = slug.clone();
    Effect::new(move |_| match podcast {
        Podcast::Ronzheimer => {
            if let Some(Ok(b)) = vd.0.get() {
                if !b.people.iter().any(|p| p.key == slug_for_effect) {
                    triggers.need_ug.set(true);
                }
            }
        }
        Podcast::Ungeskriptet => {
            if let Some(Ok(b)) = ud.0.get() {
                if !b.people.iter().any(|p| p.key == slug_for_effect) {
                    triggers.need_rz.set(true);
                }
            }
        }
    });

    view! {
        <article class="person-page">
            {move || {
                let (primary, secondary, sec_pod) = match podcast {
                    Podcast::Ronzheimer => (vd.0.get(), ud.0.get(), Podcast::Ungeskriptet),
                    Podcast::Ungeskriptet => (ud.0.get(), vd.0.get(), Podcast::Ronzheimer),
                };

                let found = match &primary {
                    Some(Ok(b)) => b.people.iter().find(|p| p.key == slug).cloned().map(|p| (p, podcast)),
                    _ => None,
                }
                .or_else(|| match &secondary {
                    Some(Ok(b)) => b.people.iter().find(|p| p.key == slug).cloned().map(|p| (p, sec_pod)),
                    _ => None,
                });

                if let Some((p, actual_pod)) = found {
                    let (back, back_label, lede) = match actual_pod {
                        Podcast::Ronzheimer => (
                            href(&Route::Home),
                            "← zurück zur Ronzheimer-Gästekarte",
                            "Ein Gast im Ronzheimer-Podcast, eingeordnet auf drei Achsen.",
                        ),
                        Podcast::Ungeskriptet => (
                            href(&Route::Ungeskriptet),
                            "← zurück zur {ungeskriptet}-Gästekarte",
                            "Ein Gast bei {ungeskriptet} (Ben Berndt), eingeordnet auf drei Achsen.",
                        ),
                    };
                    let name = p.name.clone();
                    return view! {
                        <p class="back"><a href=back>{back_label}</a></p>
                        <div class="page-head">
                            <h1>{name}</h1>
                            <p class="lede">{lede}</p>
                        </div>
                        <div class="panel person-card"><Dossier person=p link=false podcast=actual_pod /></div>
                    }
                    .into_any();
                }

                let default_back = match podcast {
                    Podcast::Ronzheimer => (href(&Route::Home), "← zurück zur Ronzheimer-Gästekarte"),
                    Podcast::Ungeskriptet => (href(&Route::Ungeskriptet), "← zurück zur {ungeskriptet}-Gästekarte"),
                };

                match (&primary, &secondary) {
                    (Some(Err(e)), _) if !e.is_empty() => view! {
                        <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                        <p class="error">{e.clone()}</p>
                    }
                    .into_any(),
                    (Some(Ok(_)), Some(Ok(_))) => view! {
                        <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                        <p class="error">{format!("Person `{slug}` nicht gefunden")}</p>
                    }
                    .into_any(),
                    _ => view! {
                        <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                        <p class="loading">"Daten laden …"</p>
                    }
                    .into_any(),
                }
            }}
        </article>
    }
}
