//! A person page with a full dossier, linkable as `#/person/<key>`,
//! `#/ungeskriptet/person/<key>`, or `#/jungundnaiv/person/<key>`. Falls back to the other
//! podcast bundles so `person:<key>` links from the shared notebook work.

use leptos::prelude::*;

use crate::dossier::Dossier;
use crate::router::{Route, href};
use crate::{BundleTriggers, JungUndNaivData, Podcast, UngeskriptetData, ViewerData};

#[component]
pub fn PersonPage(
    slug: String,
    #[prop(default = Podcast::Ronzheimer)] podcast: Podcast,
) -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let jd = expect_context::<JungUndNaivData>();
    let triggers = expect_context::<BundleTriggers>();

    let slug_for_effect = slug.clone();
    Effect::new(move |_| match podcast {
        Podcast::Ronzheimer => {
            if let Some(Ok(b)) = vd.0.get() {
                if !b.people.iter().any(|p| p.key == slug_for_effect) {
                    triggers.need_ug.set(true);
                    triggers.need_jn.set(true);
                }
            }
        }
        Podcast::Ungeskriptet => {
            if let Some(Ok(b)) = ud.0.get() {
                if !b.people.iter().any(|p| p.key == slug_for_effect) {
                    triggers.need_rz.set(true);
                    triggers.need_jn.set(true);
                }
            }
        }
        Podcast::JungUndNaiv => {
            if let Some(Ok(b)) = jd.0.get() {
                if !b.people.iter().any(|p| p.key == slug_for_effect) {
                    triggers.need_rz.set(true);
                    triggers.need_ug.set(true);
                }
            }
        }
    });

    view! {
        <article class="person-page">
            {move || {
                let sources: Vec<(Option<Result<crate::data::ViewerBundle, String>>, Podcast)> = match podcast {
                    Podcast::Ronzheimer => vec![
                        (vd.0.get(), Podcast::Ronzheimer),
                        (ud.0.get(), Podcast::Ungeskriptet),
                        (jd.0.get(), Podcast::JungUndNaiv),
                    ],
                    Podcast::Ungeskriptet => vec![
                        (ud.0.get(), Podcast::Ungeskriptet),
                        (vd.0.get(), Podcast::Ronzheimer),
                        (jd.0.get(), Podcast::JungUndNaiv),
                    ],
                    Podcast::JungUndNaiv => vec![
                        (jd.0.get(), Podcast::JungUndNaiv),
                        (vd.0.get(), Podcast::Ronzheimer),
                        (ud.0.get(), Podcast::Ungeskriptet),
                    ],
                };

                let mut found = None;
                for (b, pod) in &sources {
                    if let Some(Ok(bundle)) = b {
                        if let Some(p) = bundle.people.iter().find(|p| p.key == slug).cloned() {
                            found = Some((p, *pod));
                            break;
                        }
                    }
                }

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
                        Podcast::JungUndNaiv => (
                            href(&Route::JungUndNaiv),
                            "← zurück zur Jung-&-Naiv-Gästekarte",
                            "Ein Gast bei Jung & Naiv (Tilo Jung), eingeordnet auf drei Achsen.",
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
                    Podcast::JungUndNaiv => (href(&Route::JungUndNaiv), "← zurück zur Jung-&-Naiv-Gästekarte"),
                };

                let any_err = sources.iter().find_map(|(b, _)| match b { Some(Err(e)) if !e.is_empty() => Some(e.clone()), _ => None });
                let all_loaded = sources.iter().all(|(b, _)| matches!(b, Some(Ok(_))));

                if let Some(e) = any_err {
                    return view! {
                        <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                        <p class="error">{e}</p>
                    }
                    .into_any();
                }
                if all_loaded {
                    return view! {
                        <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                        <p class="error">{format!("Person `{slug}` nicht gefunden")}</p>
                    }
                    .into_any();
                }
                view! {
                    <p class="back"><a href=default_back.0>{default_back.1}</a></p>
                    <p class="loading">"Daten laden …"</p>
                }
                .into_any()
            }}
        </article>
    }
}
