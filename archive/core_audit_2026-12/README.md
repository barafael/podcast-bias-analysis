# Blind-Prüfung der Kernachsen durch ein anderes Modell (Dezember 2026)

**Stand (27.12.2026): abgeschlossen, alle 15 Dateien (150 Personen) ausgewertet und in `audit` geladen.**

## Warum

Seit Runde r9 sind die Kernachsen `lr`, `ki`, `la` an den Parteipositionen des Chapel Hill Expert Survey 2024
ausgerichtet ([`../recalibration_2026-12-20/`](../recalibration_2026-12-20/README.md)). Der Abgleich mit dem Survey
zeigt seitdem nur noch, dass die Ausrichtung angewandt wurde. Alle Recherchen und Prüfungen der Kernachsen liefen
bisher mit Modellen derselben Familie; deren Fehler können gleichgerichtet sein. Die Kernachsen der Jung-&-Naiv-Gäste
wurden nie verblindet geprüft.

Diese Prüfung lässt ein Modell einer **anderen Familie** dieselben Personen neu einordnen, mit eigener Webrecherche
und ohne die gespeicherten Werte zu kennen.

## Stichprobe

[`build_batches.py`](build_batches.py) (Seed 20261221): alle 110 Personen mit Kernwert aus Jung & Naiv, dazu je 20
zufällige aus RONZHEIMER. und {ungeskriptet}, die nicht bei Jung & Naiv waren; 150 Personen in 15 Dateien. Eine
Eingabe enthält nur Name, Kurzbeschreibung, Zugehörigkeit und bis zu drei Folgentitel, keine Werte, keine Belege.

## Was die Prüfung misst und was nicht

Die Anleitung ([`instructions.md`](instructions.md)) enthält dieselben Parteibezugspunkte wie die Runde r9. Die
Übereinstimmung misst also, ob ein unabhängiger Rechercheur **mit demselben Maßstab** dieselben Werte findet: die
Unsicherheit aus Recherche und Urteil, nicht die Wahl des Maßstabs.

## Ablauf

1. Durchführung durch den Nutzer mit dem anderen Werkzeug: [`RUN.md`](RUN.md).
2. `resolve.py`: Weiterleitungslinks des Suchwerkzeugs auflösen (Originale in `results/*.orig`).
3. `check.py`: Format und Vollständigkeit.
4. `evaluate.py`: je Achse r, mittlere Abweichung, Fälle ab 0,5 (`flags.json`), getrennt für Jung & Naiv.
5. `to_audit.py`, dann `python3 db.py audit lr|ki|la archive/core_audit_2026-12/audit/<achse>.jsonl --date …`
   (zuerst mit `--dry-run`). Werte in der Datenbank ändern sich dadurch nicht; eine Übernahme wäre eine eigene Runde
   nach Durchsicht von `flags.json`.

## Ergebnis (15 von 15 Dateien, 150 Personen)

| Achse | beide mit Wert | r | mittl. Δ | mittl. \|Δ\| | \|Δ\| ≥ 0,5 | Vorzeichen gekippt | nur Datenbank | nur Prüfung |
|---|---|---|---|---|---|---|---|---|
| `lr` (bis r9) | 92 | 0,98 | −0,02 | 0,13 | 4 | 0 | 1 | 38 |
| `ki` | 100 | 0,98 | −0,01 | 0,13 | 3 | 0 | 0 | 23 |
| `la` | 120 | 0,97 | −0,04 | 0,16 | 7 | 0 | 6 | 21 |

Für die bisher nie geprüften Jung-&-Naiv-Gäste allein: r 0,98 (`lr`, 59 Paare), 0,95 (`ki`, 76), 0,94 (`la`, 93),
mittlere Abweichung 0,11–0,17.

- **Die Werte halten einer Prüfung durch eine andere Modellfamilie stand.** Die Abweichung ist kaum größer als die,
  mit der dasselbe Modell dieselben Belege zweimal einordnet (0,04–0,11, siehe Neukalibrierung). Kein Vorzeichen kippt.
- **Kein Hinweis, dass das Werkzeug die gespeicherten Werte kannte.** Es nennt keine Seite des Projekts. Seine
  Begründungen teilen im Mittel 1,1 % der Vier-Wort-Folgen mit den gespeicherten Texten derselben Person (höchstens 9 %,
  gemeinsame Fakten wie Buchtitel), 0,0 % mit denen einer zufälligen anderen Person.
- **Die Prüfung vergibt häufiger einen Wert** als die Datenbank, vor allem `lr` (38 Fälle). Das spricht eher für eine
  großzügigere Prüfung als für Lücken der Datenbank; die Fälle stehen mit allen Belegen in `audit`.
- **Schwäche der Belege:** Das Werkzeug hat keine Seite selbst geöffnet (`page_opened` überall false) und stützt sich
  auf Suchausschnitte, im Mittel 3,6 Positionen je Person (539 insgesamt). Von 539 Weiterleitungslinks ließen sich 535
  auflösen (nur 4 nicht mehr). Fürs Laden in `audit` zählen nur aufgelöste Links.
- **14 Abweichungen ab 0,5** in `flags.json`, durchweg Ermessensfälle (etwa Kayvan Soufi-Siavash `lr` +1,5 gegen +0,7,
  Moritz Schularick `ki` +0,4 gegen −0,2, Kai Ambos `la` −1,2 gegen −0,5). Alle 450 Prüfzeilen (`lr`, `ki`, `la`) sind
  in der Tabelle `audit` gespeichert (`bestätigt`: 88 / 97 / 113; übrige `offen`).
- **Grenze:** Die Anleitung enthält dieselben Parteibezugspunkte wie r9. Gemessen ist die Unsicherheit aus Recherche
  und Urteil, nicht die Wahl des Maßstabs. Da `lr` seit Runde r10 nicht mehr erhoben wird, vergleicht `lr` mit dem
  jeweils letzten Stand bis r9.
