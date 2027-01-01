# Podcast-Gästekarte

Eine Datenbank von **Personen** aus deutschen Politik- und Gesellschaftspodcasts. An jeder Person hängen ihre
politischen Einordnungen mit Begründung und Quellen, belegte Einzelpositionen, Werke, eigene Podcasts und die Folgen,
in denen sie zu Gast war. Erfasst sind **RONZHEIMER.**, **{ungeskriptet}**, **Jung & Naiv** und **Alles gesagt?** im Zeitraum 2025/2026.

Eingeordnet wird auf drei kontinuierlichen Kernachsen (`−2.0 … +2.0`): **kollektivistisch–individualistisch**,
**liberal–autoritär** und **Taube–Falke** (Haltung zu militärischer Gewalt und Abschreckung, seit Runde r10; ersetzt
links–rechts, das sich fast vollständig aus den beiden anderen ergab, siehe `archive/hd_axis/`). Dazu kommen, wo eine
Position erfasst ist, zwei optionale Achsen: **Israel/Palästina** (`ip`) und **Ukraine/Russland** (`ur`). Der Status
(„eingeordnet“, „teilweise“) richtet sich vorerst nur nach kollektivistisch–individualistisch und liberal–autoritär.

**Website:** <https://barafael.github.io/podcast-bias-analysis/>

Die Seite ist reines Static Hosting. SurrealDB 3.3 läuft als WebAssembly im Browser; jede Karte und jede Liste ist das
Ergebnis einer Abfrage, die man im Notizbuch ansehen und ändern kann. Abfragen verlassen den Browser nicht.

## Datenmodell

```
person ──appeared_in──> episode ──podcast──> podcast
person ──hosts────────> podcast
person ──wrote────────> publication
standing.person                 eine Einordnung je Person und Recherche-Runde
stance.person, stance.standing  eine belegte Einzelposition daraus
```

Die aktuelle Einordnung wird nicht kopiert, sondern gefunden: `fn::current_standing(person)` liefert die jüngste,
frühere bleiben als Verlauf erhalten. Keine Einordnung (`NONE`) heißt „noch nicht recherchiert“, Status `n.e.` heißt
„recherchiert, aber nicht belegbar“. Details: [`schema.surql`](schema.surql).

## Inhalt

- `schema.surql` — Datenbankschema
- `workspace.toml`, `cargo xtask` — das Werkzeug für die Daten: Podcasts, Gästelisten, Runden mit Entscheidungen, Export
  (Code in `web/crates/xtask/`, Anleitung für Agenten in [`AGENTS.md`](AGENTS.md))
- `rounds/` — eine Runde je Verzeichnis: Anleitung, Pakete, Ergebnisse, Entscheidungen
- `web/` — Website, Abfragen und nativer Check ([`web/README.md`](web/README.md));
  der Datenbank-Export liegt in `web/crates/rzapp/public/data/`
- `archive/research/` — Rohdaten der Recherche, Anleitungen und Blind-Audits je Podcast
  ([Ronzheimer](archive/research/ronzheimer/AUDIT_R3_BLIND.md),
  [{ungeskriptet}](archive/research/ungeskriptet/AUDIT_BLIND.md),
  [Jung & Naiv](archive/research/jungundnaiv/AUDIT_BLIND.md);
  aktuelle Anleitung für neue Gäste und Runden: [`INSTRUCTIONS_R10.md`](archive/research/INSTRUCTIONS_R10.md), mit
  Bezugspunkten aus dem Chapel Hill Expert Survey 2024 und den fünf Fragen zu Taube–Falke)
- `archive/publications/` — übernommene Werke und was weggelassen wurde
- `archive/importers/`, `archive/r1/`, `archive/migrate_people_first.py`, `archive/db.py` — frühere Skripte, nicht mehr in
  Gebrauch (`db.py` brauchte einen SurrealDB-Server; seine Befehle `publications` und `audit` hat xtask noch nicht)
- `archive/process_review_2027-01.md` — warum die Runden seit Januar 2027 über xtask laufen

## Mit den Daten arbeiten

Für Menschen und Coding-Agenten. Maßgeblich ist der Text-Export in Git (`web/crates/rzapp/public/data/`). Jeder Befehl
lädt ihn in ein eingebettetes SurrealDB 3.3, dieselbe Datenbank, die auf der Website läuft, arbeitet dort und schreibt
den Export zurück. Es braucht keinen Datenbank-Server, keinen Container und keine Zugangsdaten.

```bash
cargo xtask status        # Stand der Daten und jeder Runde, und der nächste Befehl
cargo xtask --help        # alle Befehle; --json bei jedem Befehl für maschinenlesbare Ausgabe
```

**Regeln**

- Daten nie direkt in `web/crates/rzapp/public/data/` ändern. Änderungen laufen über eine Runde, damit jede Änderung
  eine Begründung hat (Tabelle `decision`).
- Einordnungen werden nicht überschrieben: jede Runde schreibt neue, frühere bleiben als Verlauf.
- Vor dem Commit `cargo xtask publish` (Export aktuell, Prüfung der Website, was sich in Git ändert). Ein Push auf `main`
  veröffentlicht die Seite.

### Abfragen

`query` führt SurrealQL auf den geladenen Daten aus; Änderungen werden verworfen (außer mit `--write`). Schlüssel einer
Person ist ihr Name klein, ohne Umlaute, mit Unterstrichen: `person:jana_hensel`.

```bash
cargo xtask query 'SELECT id, name, fn::current_standing(id).{ki, la, hd, ip, ur, status, confidence} AS s
                   FROM person WHERE string::lowercase(name) CONTAINS "gysi";'
cargo xtask query 'SELECT * FROM decision WHERE person = person:ahmad_mansour;'   # warum sich etwas änderte
cargo xtask query 'SELECT * FROM round ORDER BY applied_at;'                      # alle Runden mit Ziel und Methode
```

Weitere Beispiele stehen in `web/crates/rzcore/src/gallery.rs`, die Abfragen der Website in
`web/crates/rzcore/src/queries.rs`.

### Eine Runde

Eine Runde ändert Einordnungen: `research` (Webrecherche, neue oder bekannte Personen), `rescore` (neu einordnen nur aus
den gespeicherten Belegen, alte Werte verborgen) oder `text` (nur Sprache). Jede hat ein Verzeichnis `rounds/NAME/`.

```bash
cargo xtask round new research r12 --goal "Neue Gäste von Alles gesagt? einordnen" \
    --select "SELECT VALUE record::id(id) FROM person WHERE fn::current_standing(id) = NONE AND count(->appeared_in) > 0"
cargo xtask round batches r12            # Pakete für die Bearbeiter (Subagenten)
cargo xtask round prompt r12 1           # der vollständige Auftrag für Paket 1 (--write: alle als Dateien)
cargo xtask round check r12              # Ergebnisse vollständig und gültig?
cargo xtask round review r12             # Änderungen sortieren: übernommen oder markiert (review.md)
cargo xtask round decide r12 ID --accept|--reject|--edit WERT --reason "…"   # ID auch als Muster: 'merz.*', '*.sources'
cargo xtask round compare r12            # alt gegen neu je Person und Achse, für schon eingeordnete Personen
cargo xtask round build r12              # neue Einordnungen aus Stand, Regeln, Ergebnissen und Entscheidungen
cargo xtask round apply r12              # einspielen, Runde und Entscheidungen speichern, exportieren
cargo xtask publish
```

Seltener: `round new … --fields identity,affiliation` (nur diese Felder; eine Forschungsrunde ergänzt dann
`sources`, ersetzt sie nicht), `round new … --min-sources 5` (`check` warnt bei weniger), `round new … --extra DATEI` (zusätzliche Anleitung nur für diese Runde, z. B. zur Gründlichkeit),
`round rebase r12` (hat eine andere Runde dieselben Personen inzwischen eingespielt, verweigert `apply`; `rebase`
nimmt den neuen Stand als Grundlage, frühere Entscheidungen zu diesen Personen verfallen), `round drop r12 --reason
"…"` (Runde schließen, ohne einzuspielen).

- Die Bearbeiter schreiben zu jeder Änderung `changes` (was und warum) und `unsure` (wo sie abwägen mussten, mit
  `level`: `rounding` für eine Wahl zwischen belegten Werten, ohne Markierung; `evidence` für Zweifel am Beleg,
  markiert). Eine abgebrochene Person schreiben sie mit `complete: false`; `check` zählt sie als offen.
- Neubewertungen (`rescore`) sind verblindet: die Bearbeiter sehen nur Identität, Quellen und Positionen ohne Achse
  und Wert, keine Begründungstexte. Forschungsrunden zeigen bei schon eingeordneten Personen die bisherigen Quellen
  (`known_sources`, nur die Adressen).
- Eine Änderung ohne Markierung wird mit der Begründung des Bearbeiters übernommen. Markiert werden unter anderem:
  Unsicherheit, fehlende Begründung, verlorene Zahlen, stark gekürzte Texte, entfallene Werte, Änderungen um 0,5 und mehr,
  Vorzeichenwechsel, entfallene Quellen. Markierte Änderungen brauchen eine Entscheidung mit Grund.
- Mechanisches erledigen Regeln vor den Bearbeitern (`cargo xtask rules`), z. B. `axis-names`; sie erscheinen als
  Entscheidungen `by: rule`. Ohne Markierung übernommene Änderungen stehen als `by: worker`, Durchsichten als
  `agent` oder `human`.
- Die Anleitung je Art von Runde steht in `workspace.toml` (`[methods]`) und wird beim Anlegen in die Runde kopiert.
- Format einer Einordnung: wie in [`INSTRUCTIONS_R10.md`](archive/research/INSTRUCTIONS_R10.md), Abschnitt „Ausgabe“.
  `null` heißt „nicht belegbar“, `0.0` „belegt in der Mitte“; fehlt `ip` oder `ur`, bleibt der bisherige Wert.

### Podcasts und Gästelisten

```bash
cargo xtask podcast add allesgesagt "Alles gesagt?" --host "Christoph Amend" --host "Jochen Wegner"
cargo xtask podcast feed allesgesagt --url FEED --found-via "Apple iTunes-Suche …"   # Feed und wie er gefunden wurde
cargo xtask podcast fetch allesgesagt --since 2025-01-01                  # Folgen aus dem RSS-Feed
cargo xtask podcast guests batches allesgesagt                          # Folgen ohne Gästeliste, für Bearbeiter
cargo xtask podcast guests prompt allesgesagt 1
cargo xtask podcast guests check allesgesagt                            # unsichere und ähnliche Namen
cargo xtask podcast guests decide allesgesagt ID --accept --reason "…"
cargo xtask podcast guests apply allesgesagt --round g1                 # Personen und Auftritte, mit Begründung
```

### Ausprobieren ohne die echten Daten

```bash
cargo xtask init /tmp/probe --from .     # leerer Arbeitsbereich mit Schema und Anleitungen
cargo xtask --workspace /tmp/probe status
```

## Website bauen

```bash
(cd web && cargo run -p rzcheck --release)            # alle Abfragen und der Schreibschutz, ohne Browser
(cd web/crates/rzapp && trunk serve --release)        # http://127.0.0.1:8772
./web/build.sh                                        # Produktions-Build nach web/crates/rzapp/dist/
```

`.github/workflows/pages.yml` baut bei jedem Push auf `main` aus dem Export in Git (`PUBLIC_URL=/<repo>/`) und
veröffentlicht über GitHub Pages. Eine Datenbank braucht der Build nicht.

## Daten und Methodik

- Alle Quellen sind kanonische, aufgelöste Direkt-URLs ohne duplizierte oder abgelaufene Weiterleitungslinks.
- Alle Achsen laufen von `−2.0` bis `+2.0` (1 Nachkommastelle); `0.0` heißt Mitte, `NONE` heißt „nicht belegbar“.
- `ip` (−2 palästinensisch-solidarisch bzw. scharf israel-kritisch … +2 pro-israelisch) ist meist `NONE`, zählt nicht für
  Status und Konfidenz und wurde blind gegengeprüft, bei 62 von 73 Personen aber nur mit begrenzter Suche; einige Werte sind vorläufig. Fehlt das Feld in einer Importdatei, bleibt der bisherige Wert
  stehen; `null` entfernt ihn. Herkunft: [`archive/ip_axis/`](archive/ip_axis/README.md).
- `ur` (−2 klar russlandnah … −1 gegen Waffenlieferungen, für sofortige Verhandlungen … +1 für Unterstützung der Ukraine
  … +2 klar pro-ukrainisch) ist ebenso optional und gilt nur für 91 Personen. Die Werte stammen allein aus den erfassten
  Positionen zum Ukraine-Krieg. Herkunft: [`archive/ur_axis/`](archive/ur_axis/README.md).
- Beide optionalen Achsen wurden am 18.12.2026 vollständig blind gegengeprüft (je r = 0,96); 27 Werte wurden als Runde `r7`
  übernommen: [`archive/topic_audit_2026-12-18/`](archive/topic_audit_2026-12-18/README.md). Die 13 Fälle ohne
  Prüfwert wurden danach gründlicher nachgeprüft; 6 Werte kamen als Runde `r8` hinzu, 2 Fälle blieben ohne Beleg.
  Jede Prüfung steht mit allen Belegen in der Tabelle `audit` und auf der Personenseite unter „Gegenprüfungen“.
- Alle eingeordneten Gäste wurden unabhängig geprüft/gegengelesen (Blind-Audit bzw. Qualitätsabgleich; `r = 0,95–0,99`, kaum Bias;
  zusätzlich 150 Personen verblindet durch ein Modell einer anderen Familie geprüft, `r = 0,97–0,98`, in `audit`:
  [`archive/core_audit_2026-12/`](archive/core_audit_2026-12/README.md)).
  Weitere Dokumentation: die Audits unter `archive/research/`.
- Werke stammen nur aus den Texten der Recherche; die Listen sind nicht vollständig.

## Lizenzen

Eigener Code: MIT OR Apache-2.0. SurrealDB steht unter der Business Source License 1.1; Plotly (`gl3d`)
unter der MIT-Lizenz. Die zitierten Inhalte und Quellen gehören ihren jeweiligen Urhebern.
