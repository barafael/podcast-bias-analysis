# Podcast-Gästekarte

Eine Datenbank von **Personen** aus deutschen Politik- und Gesellschaftspodcasts. An jeder Person hängen ihre
politischen Einordnungen mit Begründung und Quellen, belegte Einzelpositionen, Werke, eigene Podcasts und die Folgen,
in denen sie zu Gast war. Erfasst sind **RONZHEIMER.**, **{ungeskriptet}** und **Jung & Naiv** im Zeitraum 2025/2026.

Eingeordnet wird auf drei kontinuierlichen Kernachsen (`−2.0 … +2.0`): **links–rechts**, **liberal–autoritär** und
**kollektivistisch–individualistisch**. Dazu kommt, wo eine Position erfasst ist, eine optionale vierte Achse
**Israel/Palästina** (`ip`).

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
  aktuelle Anleitung: [`INSTRUCTIONS_JN.md`](archive/research/jungundnaiv/INSTRUCTIONS_JN.md))
- `archive/publications/` — übernommene Werke und was weggelassen wurde
- `archive/importers/`, `archive/r1/`, `archive/migrate_people_first.py` — frühere Skripte, nicht mehr in Gebrauch

## Mit den Daten arbeiten

Maßgeblich ist die SurrealDB-Datenbank. Git enthält davon einen vollständigen Text-Export, den die Website ausliefert.
Nach jeder Änderung: `python3 db.py export`, dann committen.

```bash
docker start ronzheimer-surrealdb        # Zugang: .surreal-credentials, SURREAL_DB=personen

python3 db.py export                     # Datenbank -> Export in Git
python3 db.py export --check             # ist der Export aktuell?
python3 db.py restore                    # Export -> leere Datenbank (überschreibt nichts)

# Neue oder überarbeitete Einordnungen als eigene Runde; erst prüfen, dann laden
python3 db.py import --round r4 --guests guests.jsonl --changed-only --dry-run
python3 db.py import --round r4 --guests guests.jsonl --changed-only

# Neuer Podcast
python3 db.py add-podcast KEY "Name" --host "Name"
python3 db.py import --round r5 --guests guests.jsonl --podcast KEY --episodes episodes.json
```

`import` prüft Wertebereiche, Themen, Begründungen und Quellen und lädt entweder alles oder nichts. Eine neue Runde
ergänzt den Verlauf einer Person und überschreibt keine frühere Einordnung.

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
  Status und Konfidenz und war nicht Teil der Blind-Audits. Fehlt das Feld in einer Importdatei, bleibt der bisherige Wert
  stehen; `null` entfernt ihn. Herkunft: [`archive/ip_axis/`](archive/ip_axis/README.md).
- Alle eingeordneten Gäste wurden unabhängig geprüft/gegengelesen (Blind-Audit bzw. Qualitätsabgleich; `r = 0,95–0,99`, kaum Bias).
  Dokumentation: die Audits unter `archive/research/`.
- Werke stammen nur aus den Texten der Recherche; die Listen sind nicht vollständig.

## Lizenzen

Eigener Code: MIT OR Apache-2.0. SurrealDB steht unter der Business Source License 1.1; Plotly (`gl3d`)
unter der MIT-Lizenz. Die zitierten Inhalte und Quellen gehören ihren jeweiligen Urhebern.
