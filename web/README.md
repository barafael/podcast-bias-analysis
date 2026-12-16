# Podcast-Gästekarte — Web-App (`web/`)

Statische, clientseitige Leptos-App: Karten je Podcast (2D-Projektionen und 3D-Punktwolke mit Plotly `gl3d`), eine Seite
je Person und ein SurrealQL-Notizbuch, alles auf Basis von [SurrealDB 3.3](https://surrealdb.com) (WASM) im Browser.

## Aufbau

```
web/
├── build.sh                    trunk build --release -> crates/rzapp/dist/
└── crates/
    ├── rzcore/
    │   ├── src/queries.rs      alle Abfragen hinter den Seiten
    │   ├── src/gallery.rs      Beispielabfragen fürs Notizbuch
    │   └── src/engine.rs       Datensatz laden, versiegeln, abfragen
    ├── rzworker/               Web-Worker mit der Datenbank
    ├── rzapp/
    │   ├── src/kb.rs           Verbindung zum Worker; `live` hält Seiten und Abfragen synchron
    │   ├── src/loading.rs      Ladeanzeige
    │   ├── src/viewer.rs       Karte, Filter und Gästeliste eines Podcasts
    │   ├── src/dossier.rs      eine Person mit allem, was an ihr hängt
    │   ├── src/notebook.rs     Notizbuch
    │   ├── plot3d.js           Plotly-Brücke
    │   ├── rzworker_loader.js  lädt die Engine mit Fortschritt und behält sie im Browser-Speicher
    │   └── public/data/        Export der Datenbank (`python3 db.py export`)
    └── rzcheck/                nativer Check: laden, versiegeln, alle Abfragen, Schreibschutz
```

Routen: `#/` (erster Podcast), `#/<podcast>`, `#/person/<key>`, `#/notebook?q=…`, `#/about`. Ältere Links der Form
`#/<podcast>/person/<key>` führen auf die Seite der Person. Tabs entstehen aus den Podcasts in der Datenbank.

## Laden

Beim Öffnen lädt der Worker die Engine (gut 26 MB, komprimiert rund 7 MB) und den Datensatz (komprimiert rund 1,3 MB).
Gemessen bei 16 Mbit/s: etwa 7,5 s beim ersten Besuch, knapp 3 s danach. Der Speicher-Schlüssel ist ein Hash über
Datensatz und Engine-Quellen (`build.sh`); lokale `trunk serve`-Builds nutzen den Speicher nicht.

## Entwickeln

```bash
cd web && cargo run -p rzcheck --release
(cd crates/rzapp && trunk serve --release)      # http://127.0.0.1:8772
PUBLIC_URL=/podcast-bias-analysis/ ./build.sh   # wie auf GitHub Pages
```
