# Achse Ukraine/Russland (`ur`)

Optionale Achse zur Haltung gegenüber Russlands Krieg gegen die Ukraine, eingeführt im Dezember 2026.

| Wert | Bedeutung |
|---|---|
| −2 | klar russlandnah: Kreml-Narrative, Schuld bei NATO/USA, gegen Sanktionen und Hilfe |
| −1 | gegen Waffenlieferungen, für sofortige Verhandlungen und Kompromisse |
| 0 | ausgewogen oder nur ein schwacher Hinweis |
| +1 | für Sanktionen und Unterstützung der Ukraine |
| +2 | klar pro-ukrainisch: umfassende Militärhilfe, gegen jeden Diktatfrieden |

## Herkunft

- Grundlage sind allein die schon erfassten Positionen mit `topic = 'ukraine_russland'` an der aktuellen Einordnung
  (107 Positionen von 100 Personen) und die Begründungstexte dazu. Es gab keine neue Recherche.
- 90 Personen haben einen Wert; bei 10 sagen die Positionen nichts über die Haltung aus (reine Analyse, etwa zu
  Sanktionen oder zur russischen Wirtschaft). Wie bei `ip` stehen die Werte nur an der aktuellen Einordnung, ältere Runden
  bleiben ohne Wert, und die Positionen, auf denen ein Wert beruht, tragen die Achse `ur`.
- Nachträglich (`additions.py`, Dezember 2026) kamen zwei belegte Positionen dazu, die vorher fehlten:
  Tobias Huch `ur` +1.0 (Medikamentenlieferungen in die Ukraine 2022, merkurist.de; eine Meinung zum Krieg ist dort
  nicht zitiert, daher nicht höher) und Torsten Heinrich `ip` +1.0 (eigener Beitrag auf X, März 2024, gegen den
  Genozid-Vorwurf an Israel). Beide beruhen auf je einer Quelle.
- Blind gegengeprüft am 18.12.2026 (r = 0,96), 13 Werte übernommen: [`archive/topic_audit_2026-12-18/`](../topic_audit_2026-12-18/README.md).
- Status und Konfidenz einer Person beziehen sich weiter nur auf die drei Kernachsen.

## Dateien

- `values.jsonl`: Wert und gekennzeichnete Positionen je Person.
- `additions.py`: die beiden nachträglichen Positionen.
- `apply.py`: hat die Werte einmalig in die Datenbank geschrieben (`python3 archive/ur_axis/apply.py`, danach
  `python3 db.py export`).
