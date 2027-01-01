# Für Coding-Agenten

Dieses Repository ist eine Datenbank von Podcast-Gästen mit politischen Einordnungen (README.md). Die Daten ändern sich
nur über `cargo xtask`, und jede Änderung trägt eine Begründung.

## Anfangen

```bash
cargo xtask status          # Stand, offene Runden, der nächste Befehl
cargo xtask --json status   # dasselbe als JSON: {"ok": true, "data": {...}, "text": "..."}
```

Jeder Befehl sagt am Ende, was als Nächstes kommt („Weiter: …“), und gibt mit `--json` ein Feld `next` aus. Befehle
fragen nie nach und lassen sich gefahrlos wiederholen; was schreibt, prüft vorher alles und schreibt sonst nichts.

## Arbeitsweise

- **Bearbeiter sind Subagenten.** `cargo xtask round prompt NAME --write` schreibt je Paket eine Auftragsdatei und
  nennt den kurzen Auftrag, der auf sie verweist; ein Subagent je Paket, parallel (tiefe Webrecherche: nicht mehr als
  etwa sechs zugleich, sonst greift das Nutzungslimit mitten in der Arbeit). Der Auftrag ist vollständig: Dateien, Format, Regeln, Anleitung. Die
  Bearbeiter sehen nur ihr Paket, nicht das Repository oder die Datenbank.
- **Inhaltliches gehört in die Dateien, nicht in den Chat.** Was ein Bearbeiter abwägt, steht in `changes` und `unsure`
  seiner Ergebnisse; was du entscheidest, steht mit `--reason` in `decisions.jsonl`.
- **Markierte Änderungen entscheidet ein Mensch**, außer er hat dir die Durchsicht ausdrücklich übertragen; dann
  `--by agent` und eine Begründung, die ohne den Chat verständlich ist.
- **Nie** Dateien unter `web/crates/rzapp/public/data/`, `rounds/*/base.jsonl` oder `rounds/*/build.jsonl` von Hand ändern.
  Ergebnisse der Bearbeiter nur ändern, um Formfehler zu beheben, die `round check` meldet, und das im Commit nennen.
- Commit und Push erst, wenn der Mensch es will. `cargo xtask publish` zeigt, was sich ändert.

## Ausprobieren

`cargo xtask init DIR --from .` legt einen leeren Arbeitsbereich mit Schema und Anleitungen an; mit
`--workspace DIR` arbeiten alle Befehle dort, ohne die echten Daten zu berühren.
