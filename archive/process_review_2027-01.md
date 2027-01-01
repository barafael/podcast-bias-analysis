# Durchsicht des Ablaufs der Runden r7–r11 (Januar 2027)

Grundlage für die Neugestaltung als `cargo xtask` (siehe `web/crates/xtask/`). Durchgesehen wurden
`topic_audit_2026-12-18/` (r7, r8), `recalibration_2026-12-20/` (r9), `hd_axis/` (r10), `text_round_r11/` (r11), dazu
`core_audit_2026-12/`, `fragenkatalog_pilot_2026-12/`, `ip_axis/` (r4, r6) und `ur_axis/`.

## Der Ablauf, den jede Runde neu gebaut hat

1. Personen aus der Datenbank auswählen, Pakete schreiben, dabei verbergen, was die Bearbeiter nicht sehen sollen
   (`build_inputs.py`, `build_batches.py`, `select.py`, `in/part_*.jsonl`).
2. Subagenten bearbeiten die Pakete nach einer Anleitung → `results/*.jsonl`.
3. Ein Skript prüft Vollständigkeit und Form (`check_results.py`, `check.py`, Prüfungen in `build_r11.py`).
4. Alt gegen neu vergleichen, Auffälligkeiten durchsehen, Entscheidungen festhalten (`compare.py`, `flags.json`,
   `decisions.json`, `review_notes.md`).
5. `build_rNN.py`: aktuelle Einordnung plus Änderungen → Importdatei.
6. Von Hand in Teile zerlegen, importieren, exportieren, prüfen, committen, pushen.

## Befunde

**Begründungen gehen verloren.**
- r9 hat `decisions.json` mit Begründung je Änderung (hier: keine Korrektur nötig, Form dokumentiert).
- r7/r8 halten nur fest, wer übernommen wurde und wer nicht, ohne Grund je Person.
- r10 hat lose Notizen in `round/review_notes.md`, ausdrücklich „für eine spätere Runde“.
- r11 hat nichts dergleichen. Drei Entscheidungen stehen nur im Sitzungsprotokoll, im Code von `build_r11.py` oder
  nirgends: Zeile „Neu kalibriert …“ ohne Werte behalten (die acht Teile waren uneins: löschen, behalten, umschreiben),
  „arms“ → „Waffenlieferungen“, die 93 Wendungen wie „rechts vom CDU-Wert“ stehen lassen.
- Die Anleitung bat die Bearbeiter, Unsicherheiten zu melden; die Meldung ging an den Chat, nicht in die Ergebnisse.
  Watzke und Gorkow fielen nur auf, weil die Hauptsitzung sie weitergab.
- Eine Einordnung trägt `round: "r11"`, aber nichts verbindet die Runde mit Methode, Datum oder Entscheidungen.

**Die Durchsicht ist zu groß.** `text_round_r11/diff.md` hat 1,2 MB und 702 Felder. Rund 670 Änderungen waren
mechanisch (Kürzel ausschreiben, Dezimalkomma), die etwa 30 echten Ermessensfragen (Radtke, Restle, Beerbaum) stehen
dazwischen.

**Wiederholte Handarbeit.**
- Import in Teilen wegen der Größengrenze des Servers (~1 MB, HTTP 413): r9 (`r9_parts/`), r10, r11.
- „Aktuelle Einordnung mit Positionen holen, links–rechts entfernen, Felder auffüllen“ in `build_r9.py`, `build_r10.py`,
  `build_r11.py`, jedes mit eigener `db()`-Hilfsfunktion.
- Ergebnisprüfung (jede Person genau einmal, Felder da, keine Kürzel, keine Zahl verloren) in drei Fassungen.
- Export, Prüfung, `rzcheck`, Commit, Push, CI jedes Mal von Hand.
- Die Datenbank lief in einem Docker-Container, der gestartet sein musste; die Website braucht keinen.

**Was sich bewährt hat.**
- Verblindung: alte Zahlen vor der Neueinordnung entfernen (r9: 713 Zahlen), zweite Bearbeitung einer Stichprobe zur
  Streuungsprüfung (r9: 40 Personen, r10: Pilot 30 Personen doppelt).
- Alles-oder-nichts-Import mit vorheriger Prüfung und Probelauf.
- Bearbeiter ohne Zugriff auf Datenbank, Repository und Website.
- Tabelle `audit` mit Begründung, Gegenbelegen und Ergebnis je Achse und Person: das Vorbild für Entscheidungen.

## Folgerungen für die Neugestaltung

- Der Text-Export in Git ist die Quelle; die Datenbank läuft eingebettet im Werkzeug (wie auf der Website). Keine
  Größengrenze, kein Container.
- Eine Runde hat ein festes Verzeichnis und eine Datei `decisions.jsonl`; die Erzeugung der Einordnungen übernimmt nur,
  was dort oder als benannte Regel steht.
- Ergebnisse der Bearbeiter haben Pflichtfelder für Änderungen mit Grund und Unsicherheiten.
- Mechanisches erledigt eine Regel vor den Bearbeitern; die Durchsicht zeigt nur Ermessensfragen.
- Jede Runde wird als Datensatz gespeichert und mit ihren Einordnungen verknüpft.
