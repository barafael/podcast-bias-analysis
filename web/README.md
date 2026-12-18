# Podcast-Gästekarte — Web-App (`web/`)

Statische, clientseitige Leptos-App: Karten je Podcast (2D-Projektionen, 3D-Punktwolke und einzelne Achsen, darunter Israel/Palästina und Ukraine/Russland, mit Plotly `gl3d`), eine Seite
je Person und ein SurrealQL-Notizbuch, alles auf Basis von [SurrealDB 3.3](https://surrealdb.com) (WASM) im Browser.

## Aufbau

```
web/
├── build.sh                    trunk build --release -> crates/rzapp/dist/
└── crates/
    ├── rzcore/
    │   ├── src/queries.rs      alle Abfragen hinter den Seiten
    │   ├── src/gallery.rs      Beispielabfragen fürs Notizbuch
    │   └── src/engine.rs       Datensatz laden (Root-Sitzung), abfragen (Gast-Sitzung)
    ├── rzworker/               Web-Worker mit der Datenbank
    ├── rzunpack/               Brotli-Entpacker für Engine und Datensatz
    ├── rzapp/
    │   ├── src/kb.rs           Verbindung zum Worker; `live` hält Seiten und Abfragen synchron
    │   ├── src/loading.rs      Ladeanzeige
    │   ├── src/viewer.rs       Karte, Filter und Gästeliste eines Podcasts
    │   ├── src/dossier.rs      eine Person mit allem, was an ihr hängt
    │   ├── src/notebook.rs     Notizbuch
    │   ├── plot3d.js           Plotly-Brücke
    │   ├── rzworker_loader.js  lädt Engine und Datensatz, siehe „Laden“
    │   └── public/data/        Export der Datenbank (`python3 db.py export`)
    └── rzcheck/                nativer Check: laden, alle Abfragen, Schreibschutz
```

Routen: `#/` (erster Podcast), `#/<podcast>`, `#/person/<key>`, `#/notebook?q=…`, `#/about`. Ältere Links der Form
`#/<podcast>/person/<key>` führen auf die Seite der Person. Tabs entstehen aus den Podcasts in der Datenbank.

## Laden

`index.html` startet den Worker, noch bevor die App selbst geladen ist. `rzworker_loader.js` holt Engine (3,7 MB, entpackt
18 MB) und Datensatz (0,8 MB) gleichzeitig und behält beide im Browser-Speicher. GitHub Pages bietet nur gzip; deshalb
packt `build.sh` sie mit Brotli, und der kleine Entpacker `rzunpack` läuft im Browser.

Zuerst wird eingelesen, was die Karten brauchen; Positionen und Werke folgen, während die Karte schon zu sehen ist. Suche,
Personenseiten und Notizbuch warten auf den vollständigen Datensatz.

Gemessen bei 16 Mbit/s bis zur fertigen Karte: rund 4,6 s beim ersten Besuch, 2 s danach. Der Speicher-Schlüssel ist ein
Hash über Datensatz und Engine-Quellen; lokale `trunk serve`-Builds nutzen weder Speicher noch Brotli.

## Entwickeln

```bash
cd web && cargo run -p rzcheck --release
(cd crates/rzapp && trunk serve --release)      # http://127.0.0.1:8772
PUBLIC_URL=/podcast-bias-analysis/ ./build.sh   # wie auf GitHub Pages; braucht trunk und brotli
```
