# Durchführung mit einem anderen Werkzeug

Die Prüfung soll mit einem Modell laufen, das nicht von Anthropic stammt (etwa das Werkzeug, mit dem die
Jung-&-Naiv-Recherche lief). Je Durchgang:

1. Dem Werkzeug zwei Dateien geben: [`instructions.md`](instructions.md) und **eine** Datei aus `batches/`
   (`batch_01.json` … `batch_15.json`, je 10 Personen). Auftrag: „Follow instructions.md for the people in
   batch_NN.json. Do web research for each person.“
2. Die Antwort als `results/batch_NN.jsonl` speichern, mit derselben Nummer wie die Eingabe. Eine Zeile je Person,
   nur JSON, ohne Markdown-Zaun.
3. Prüfen: `python3 archive/core_audit_2026-12/check.py`. Nennt es Fehler, den Durchgang wiederholen oder die
   Zeile im Werkzeug korrigieren lassen, nicht von Hand Werte ändern.

Nicht nötig: Werte oder Begründungen nachbessern. Was das Werkzeug liefert, ist das Ergebnis.

Danach übernimmt Claude: `resolve.py` (Weiterleitungslinks auflösen), `check.py`, `evaluate.py` (Abgleich mit der
Datenbank) und das Laden in die Tabelle `audit`.
