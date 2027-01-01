# Textrunde r11: Begründungen ohne Achsenkürzel und ohne links–rechts

Du überarbeitest die Begründungstexte (`evidence`) und Anmerkungen (`note`) einer Personendatenbank. **Nur die Sprache
ändert sich, nicht der Inhalt.** Keine Websuche, kein eigenes Wissen über die Personen, keine neuen Fakten.

Eingabe: eine JSONL-Datei, je Zeile `{"name", "evidence", "note"}`. Ausgabe: eine JSONL-Datei mit genau denselben
Personen in derselben Reihenfolge, je Zeile `{"name", "evidence", "note"}` (beide als String, leer bleibt leer).

## Was zu tun ist

1. **Achsenkürzel ausschreiben**, überall, auch in Klammern und Aufzählungen:
   - `ki` → „kollektivistisch–individualistisch“ (im Satz auch „auf der Achse kollektivistisch–individualistisch“)
   - `la` → „liberal–autoritär“
   - `hd` → „Taube–Falke“
   - `ip` → „Israel/Palästina“
   - `ur` → „Ukraine/Russland“
   Beispiel: „la +0.6: Fordert …“ → „Liberal–autoritär +0,6: Fordert …“; „(ki -0.9)“ → „(kollektivistisch–individualistisch −0,9)“;
   „lr/ki offen“ → „kollektivistisch–individualistisch offen“. Zahlen mit Dezimalkomma und echtem Minus (−).
2. **links–rechts (`lr`) entfernen.** Die Achse wird nicht mehr erhoben.
   - Ein Abschnitt, der nur `lr` begründet („lr +1.2: Ehemalige CDU-Abgeordnete …“), fällt weg. **Enthält er Fakten,
     die sonst nirgends im Text stehen** (Parteimitgliedschaft, Ämter, Wahlkampfunterstützung, Selbstverortung), bleiben
     diese Fakten als neutraler Satz ohne Wert und ohne „links“/„rechts“-Einordnung erhalten, z. B. „Ehemalige
     CDU-Abgeordnete, 2024 zur WerteUnion gewechselt und dort stellvertretende Bundesvorsitzende.“
   - Werte und Wertänderungen zu `lr` fallen weg („lr −1.1 → −1.0, ki −0.9 → −0.8“ → „kollektivistisch–individualistisch
     −0,9 → −0,8“; „(lr -1.1)“ fällt weg).
   - Begründungen auf den anderen Achsen, die links–rechts nur nebenbei nennen, bleiben, ohne den links–rechts-Teil
     („Auf lr und ki erfolgt keine Verortung“ → „Auf kollektivistisch–individualistisch erfolgt keine Verortung“).
   - Steht danach eine Aufzählung nur noch mit einem Glied oder ein Satz ohne Aussage, glätte ihn knapp.
3. **Alles andere bleibt wörtlich**: alle Fakten, Zitate, Daten, Quellenhinweise, Werte der anderen Achsen, die Absätze
   „Begründung vor der Neukalibrierung …“ und „Taube–Falke: …“, Hinweise auf Konfidenz und Status („n.e.“ bleibt).
   Wörter wie „links“, „rechts“, „Linke“, „rechtsextrem“, „linksliberal“ in der Beschreibung von Positionen oder
   Parteien bleiben stehen; entfernt wird nur die Achse links–rechts und ihr Wert.
4. Nur echte Kürzel ersetzen: das französische „la“ oder „ur“ in Wörtern wie „Urteil“ bleibt.

## Ablauf

Schreibe nach jeder Person eine Zeile in die Ausgabedatei (anhängen). Wenn die Ausgabedatei schon Zeilen hat, mach
mit den Personen weiter, die noch fehlen. Prüfe am Ende mit `python3`, dass die Datei sich lesen lässt, jede Person
genau einmal enthält und kein Kürzel `lr`, `ki`, `la`, `hd`, `ip`, `ur` als eigenes Wort übrig ist. Melde knapp, wie
viele Personen du bearbeitet hast und wo du unsicher warst.
