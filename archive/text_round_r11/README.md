# Textrunde r11 (Dezember 2026)

Nur Sprache, keine neuen Werte: In 375 aktuellen Einordnungen nannten Begründung (`evidence`) oder Anmerkung (`note`)
Achsenkürzel oder links–rechts. Die Texte wurden nach `INSTRUCTIONS.md` umgeschrieben (Kürzel ausgeschrieben,
links–rechts mit Wert und Begründung entfernt, Fakten daraus als neutrale Sätze behalten), ohne Websuche.

- `in/`, `out/`: Texte vorher und nachher, je acht Teile.
- `build_r11.py`: baut `r11.jsonl` aus der aktuellen Einordnung und den neuen Texten; Werte, Quellen und Positionen
  bleiben. Vereinheitlicht die Zeile „Neu kalibriert … (20.12.2026).“ (ohne Werte, wenn sich dort nur links–rechts
  änderte) und prüft, dass keine Zahl einer anderen Achse verloren ging (`check.txt`; die 14 Meldungen dort betreffen
  alle Werte von links–rechts, die die Prüfung nicht als solche erkennt).
- `diff.md`: alle 702 geänderten Felder vorher/nachher. `review_phrases.txt`: 93 verbliebene Wendungen wie „rechts vom
  CDU-Wert“; sie beschreiben die Lage auf den anderen Achsen relativ zu Parteiwerten und blieben stehen.
- Import in drei Teilen (der Server nimmt höchstens etwa 1 MB je Anfrage).
