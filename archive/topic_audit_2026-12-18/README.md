# Blind-Audit der Achsen Ukraine/Russland und Israel/Palästina, 18. Dezember 2026

Alle Personen mit einem Wert auf einer der beiden optionalen Achsen wurden erneut unabhängig per Webrecherche eingeordnet:
91 auf `ur` (erste Prüfung dieser Achse) und 71 auf `ip` (dritte Prüfung). Die Prüfenden kannten weder den Wert in der
Datenbank noch die Website; Anleitungen: `ur_instructions.md`, `ip_instructions.md`.

Alle Ergebnisse stehen mit sämtlichen Belegen (Position, Datum, URL, ob die Seite geöffnet wurde, Richtung) in der
Tabelle `audit` der Datenbank, zusammen mit den beiden früheren Prüfungen von `ip` aus `archive/ip_axis/`. Auf jeder
Personenseite stehen sie unter „Gegenprüfungen“. Die Rohdaten: `ur_results.jsonl`, `ip_results.jsonl`.

## Ergebnis

| Achse | geprüft | mit Wert | r | mittlere Abweichung | Vorzeichenwechsel |
|---|---|---|---|---|---|
| Ukraine/Russland | 91 | 82 | 0,96 | 0,26 | 1 |
| Israel/Palästina | 71 | 67 | 0,96 | 0,33 | 2 |

## Was übernommen wurde

Ein Auditwert ersetzt den bisherigen (Runde `r7`, `build_r7.py` -> `r7.jsonl`, `decisions.json`), wenn er um mindestens
0,5 abweicht, die Konfidenz `hoch` oder `mittel` ist und mindestens eine Belegseite tatsächlich geöffnet wurde. Nicht
übernommen werden:

- Werte mit Konfidenz `niedrig` oder nur aus Suchtreffern,
- „kein Wert“: Die bisherigen Werte beruhen auf erfassten, belegten Positionen; dass die Suche nichts fand, widerlegt sie nicht,
- Annalena Baerbock bei `ip`: Ihr Wert stammt aus dem zweiten Audit (−0,2), das dritte kommt auf +0,5; die beiden Prüfungen
  widersprechen sich, der Wert bleibt.

So wurden 13 Werte auf `ur` und 14 auf `ip` übernommen, zusammen bei 26 Personen. Abweichungen bis 0,4 gelten als bestätigt
(62 bzw. 48).

## Abweichungen ab 0,5 und Werte ohne Auditbefund

| Person | Achse | bisher | Audit | Konfidenz | Ergebnis |
|---|---|---|---|---|---|
| Carlo Masala | Ukraine/Russland | +1.3 | +1.8 | hoch | übernommen |
| Franz-Stefan Gady | Ukraine/Russland | +0.7 | +1.4 | mittel | übernommen |
| Gustav Gressel | Ukraine/Russland | +1.4 | +1.9 | hoch | übernommen |
| Holger Friedrich | Ukraine/Russland | −0.9 | −1.5 | mittel | übernommen |
| Jakob Augstein | Ukraine/Russland | −0.8 | −1.5 | mittel | übernommen |
| Jan van Aken | Ukraine/Russland | −1.0 | −0.5 | mittel | übernommen |
| Johannes Varwick | Ukraine/Russland | −1.0 | −1.5 | mittel | übernommen |
| Julian Röpcke | Ukraine/Russland | +2.0 | +1.5 | mittel | übernommen |
| Lars Klingbeil | Ukraine/Russland | +0.8 | +1.5 | hoch | übernommen |
| Nico Lange | Ukraine/Russland | +1.0 | +2.0 | hoch | übernommen |
| Peter Neumann | Ukraine/Russland | +0.7 | +1.5 | mittel | übernommen |
| Sigmar Gabriel | Ukraine/Russland | +1.2 | +0.6 | mittel | übernommen |
| Tucker Carlson | Ukraine/Russland | −1.3 | −2.0 | hoch | übernommen |
| Béla Anda | Ukraine/Russland | +0.5 | — | — | nicht übernommen |
| Florian Schroeder | Ukraine/Russland | +1.0 | +0.5 | niedrig | nicht übernommen |
| Gerhard Conrad | Ukraine/Russland | +0.5 | — | — | nicht übernommen |
| Golineh Atai | Ukraine/Russland | +0.8 | — | — | nicht übernommen |
| Jan Fleischhauer | Ukraine/Russland | +0.8 | — | — | nicht übernommen |
| Jekaterina Schulmann | Ukraine/Russland | +1.0 | +0.5 | niedrig | nicht übernommen |
| Jörg Baberowski | Ukraine/Russland | +0.2 | −0.5 | niedrig | nicht übernommen |
| Jürgen Angelow | Ukraine/Russland | +0.2 | — | — | nicht übernommen |
| Kai Ambos | Ukraine/Russland | +0.8 | +0.3 | niedrig | nicht übernommen |
| Marina Kormbaki | Ukraine/Russland | +1.2 | — | — | nicht übernommen |
| Martin Wehrle | Ukraine/Russland | −0.8 | — | — | nicht übernommen |
| Maxim Biller | Ukraine/Russland | +1.5 | +1.0 | niedrig | nicht übernommen |
| Michael Schöllhorn | Ukraine/Russland | +0.5 | +1.0 | niedrig | nicht übernommen |
| Philip Hopf | Ukraine/Russland | −0.8 | — | — | nicht übernommen |
| Serdar Somuncu | Ukraine/Russland | −0.5 | −1.0 | niedrig | nicht übernommen |
| Stefan Thumann | Ukraine/Russland | +1.6 | — | — | nicht übernommen |
| Behzad Karim Khani | Israel/Palästina | −1.0 | −1.7 | hoch | übernommen |
| Benjamin Düsberg | Israel/Palästina | −0.4 | −1.5 | mittel | übernommen |
| Daniel Gerlach | Israel/Palästina | −0.3 | −1.0 | mittel | übernommen |
| Jakob Augstein | Israel/Palästina | −0.8 | −1.5 | mittel | übernommen |
| Kai Ambos | Israel/Palästina | −0.4 | −1.0 | mittel | übernommen |
| Kaya Yanar | Israel/Palästina | −0.8 | −1.5 | mittel | übernommen |
| Michael Lüders | Israel/Palästina | −1.0 | −2.0 | hoch | übernommen |
| Michel Abdollahi | Israel/Palästina | −0.8 | −1.5 | mittel | übernommen |
| Natalie Amiri | Israel/Palästina | +0.0 | −0.6 | mittel | übernommen |
| Norbert Röttgen | Israel/Palästina | +0.4 | +1.0 | mittel | übernommen |
| Philipp Peyman Engel | Israel/Palästina | +1.3 | +1.8 | hoch | übernommen |
| Stephan Detjen | Israel/Palästina | −0.4 | −1.2 | mittel | übernommen |
| Ulf Poschardt | Israel/Palästina | +1.5 | +2.0 | hoch | übernommen |
| Xavier Abu Eid | Israel/Palästina | −1.2 | −1.8 | hoch | übernommen |
| Annalena Baerbock | Israel/Palästina | −0.2 | +0.5 | mittel | nicht übernommen |
| Düzen Tekkal | Israel/Palästina | +0.8 | — | — | nicht übernommen |
| Isabel Cademartori | Israel/Palästina | −0.8 | — | — | nicht übernommen |
| Nina Maleika | Israel/Palästina | −1.5 | — | — | nicht übernommen |
| Noam Petri | Israel/Palästina | +1.2 | +0.5 | niedrig | nicht übernommen |
| Ronen Steinke | Israel/Palästina | +0.3 | −0.3 | niedrig | nicht übernommen |
| Torsten Heinrich | Israel/Palästina | +1.0 | — | — | nicht übernommen |
| Ussama Makdisi | Israel/Palästina | −1.2 | −1.8 | mittel | nicht übernommen |
| Yuli Novak | Israel/Palästina | −1.5 | −2.0 | hoch | nicht übernommen |

## Grenzen

- Ein erster Durchlauf brach ab, als das gemeinsame Suchkontingent erschöpft war; die nicht recherchierten Personen
  wurden in einem zweiten Durchlauf vollständig geprüft. Platzhalter ohne Recherche wurden verworfen, nicht als „kein Wert“ gezählt.
- Je Person meist 3–5 Suchen; mehrere Belege sind nur Suchtreffer (`page_opened: false`) oder stammen aus parteiischen Quellen, was im Beleg vermerkt ist.
