# Podcast-Gästekarte

Eine Datenbank von **Personen** aus deutschen Politik- und Gesellschaftspodcasts. An jeder Person hängen ihre
politischen Einordnungen mit Begründung und Quellen, belegte Einzelpositionen, Werke, eigene Podcasts und die Folgen,
in denen sie zu Gast war. Erfasst sind **RONZHEIMER.**, **{ungeskriptet}** und **Jung & Naiv** im Zeitraum 2025/2026.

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
- `db.py` — das eine Werkzeug für die Datenbank: Export, Wiederherstellung, Import, Podcasts, Werke
- `web/` — Website, Abfragen und nativer Check ([`web/README.md`](web/README.md));
  der Datenbank-Export liegt in `web/crates/rzapp/public/data/`
- `archive/research/` — Rohdaten der Recherche, Anleitungen und Blind-Audits je Podcast
  ([Ronzheimer](archive/research/ronzheimer/AUDIT_R3_BLIND.md),
  [{ungeskriptet}](archive/research/ungeskriptet/AUDIT_BLIND.md),
  [Jung & Naiv](archive/research/jungundnaiv/AUDIT_BLIND.md);
  aktuelle Anleitung: [`INSTRUCTIONS_R9.md`](archive/research/INSTRUCTIONS_R9.md), Bezugspunkte aus dem Chapel Hill
  Expert Survey 2024; für neue Recherchen zusätzlich [`INSTRUCTIONS_JN.md`](archive/research/jungundnaiv/INSTRUCTIONS_JN.md))
- `archive/publications/` — übernommene Werke und was weggelassen wurde
- `archive/importers/`, `archive/r1/`, `archive/migrate_people_first.py` — frühere Skripte, nicht mehr in Gebrauch

## Mit der Datenbank arbeiten

Für Menschen und Coding-Agenten (opencode, Claude Code …). Maßgeblich ist die SurrealDB-Datenbank; Git enthält davon einen
vollständigen Text-Export, den die Website ausliefert. Alles läuft über `python3 db.py` im Hauptverzeichnis (nur
Standardbibliothek, `--help` zeigt alle Befehle).

**Regeln**

- Daten nie direkt in `web/crates/rzapp/public/data/` ändern: Der nächste Export überschreibt das.
- Nach jeder Änderung `python3 db.py export` ausführen und den Export mit committen. Ein Push auf `main` veröffentlicht die Seite.
- Einordnungen nicht per `UPDATE` ändern, sondern als neue Runde importieren, damit der Verlauf erhalten bleibt.
- `.surreal-credentials` enthält das Passwort: nicht ausgeben, nicht committen.
- Die Datenbank `gaeste` ist der Stand vor dem Umbau. Nur `personen` benutzen.

### Verbinden

```bash
docker start ronzheimer-surrealdb        # SurrealDB auf 127.0.0.1:8000, Daten in db/
python3 db.py export --check             # Verbindung in Ordnung, Export aktuell?
```

`.surreal-credentials` liegt im Hauptverzeichnis und hat die Zeilen `SURREAL_URL`, `SURREAL_USER`, `SURREAL_PASS`,
`SURREAL_NS=ronzheimer` und `SURREAL_DB=personen`. `python3 db.py --db NAME …` benutzt eine andere Datenbank, zum Beispiel
zum Ausprobieren.

### Abfragen

`query` führt beliebiges SurrealQL aus, auch schreibendes, und gibt je Anweisung ein Ergebnis als JSON aus. Schlüssel einer
Person ist ihr Name klein, ohne Umlaute, mit Unterstrichen: `person:jana_hensel`.

```bash
# Person suchen, mit aktueller Einordnung
python3 db.py query 'SELECT id, name, fn::current_standing(id).{ki, la, hd, ip, ur, status, confidence} AS s
                     FROM person WHERE string::lowercase(name) CONTAINS "gysi";'

# Alle Einordnungen einer Person, neueste zuerst, und ihre belegten Einzelpositionen
python3 db.py query 'SELECT * FROM standing WHERE person = person:gregor_gysi ORDER BY assessed_at DESC;
                     SELECT topic, axis, value, position, source, standing.round AS runde FROM stance WHERE person = person:gregor_gysi;'

# Auftritte und Werke
python3 db.py query 'SELECT out.date AS datum, out.title AS folge, out.podcast.name AS podcast
                     FROM appeared_in WHERE in = person:jana_hensel ORDER BY datum;
                     SELECT VALUE ->wrote->publication.{title, year} FROM person:jana_hensel;'
```

Weitere Beispiele stehen in `web/crates/rzcore/src/gallery.rs`, die Abfragen der Website in
`web/crates/rzcore/src/queries.rs`.

### Einordnungen ergänzen oder ändern

Eine Datei mit einem JSON-Objekt je Zeile und Person. Alle Felder außer `ip`, `ur` und `identity_uncertain` sind Pflicht (`lr` wird seit r10 nicht mehr erhoben):

```json
{
  "name": "…",
  "identity": "…",
  "affiliation": null,
  "ki": null,
  "la": -0.8,
  "hd": -1.2,
  "ip": null,
  "confidence": "mittel",
  "evidence": "Begründung der Werte",
  "note": "",
  "verified": ["geprüfter Fakt"],
  "sources": ["https://…"],
  "stances": [
    {
      "topic": "migration",
      "axis": "la",
      "value": -0.8,
      "position": "Ein Satz.",
      "quote": null,
      "date": "2026-03",
      "source": "https://…"
    }
  ]
}
```

```bash
python3 db.py import --round r4 --guests guests.jsonl --changed-only --dry-run   # nur prüfen
python3 db.py import --round r4 --guests guests.jsonl --changed-only
python3 db.py export
```

- Immer den vollständigen Datensatz angeben; die neue Runde ersetzt die bisherige als aktuelle Einordnung.
- `null` heißt „nicht belegbar“, `0.0` heißt „belegt in der Mitte“. `confidence` ist genau dann gesetzt, wenn `ki`, `la` oder
  `hd` gesetzt ist. Positionen mit `axis` `hd` brauchen ein `item` (`spending`, `service`, `arms`, `deterrence`,
  `deployment`), andere keins. Jede `source` einer Position muss auch in `sources` stehen.
- Fehlt `ip` oder `ur`, bleibt der bisherige Wert stehen; `null` entfernt ihn.
- Der Import prüft alles und lädt entweder die ganze Datei oder nichts. Eine Person kann je Runde nur einmal vorkommen.

### Podcasts, Folgen, Werke, Wiederherstellung

```bash
python3 db.py add-podcast KEY "Name" --host "Name"
python3 db.py import --round r5 --guests guests.jsonl --podcast KEY --episodes episodes.json
                                         # episodes.json: [{guid, date, title, url, description, guests: [{name}]}]
python3 db.py publications FILE.json     # [{title, kind, year, publisher, url, authors: [Personenschlüssel]}]
python3 db.py restore                    # Export -> leere Datenbank (überschreibt nichts)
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
