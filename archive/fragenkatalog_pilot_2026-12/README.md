# Pilot des Fragenkatalogs (Dezember 2026)

**Ergebnis: Der Katalog taugt nicht als Verfahren für alle Gäste. Für Berufspolitikerinnen und -politiker füllt er
Lücken, vor allem auf `ur`; als Rechenweg für die Kernachsen verzerrt er.** Empfehlung unten.

## Aufbau

- **30 Personen** ([`select.py`](select.py), Seed 20261222, Liste mit Grund in [`people.json`](people.json)):
  10 Lückenfälle (Politiker ohne `ur` oder `ki`, FDP- und SPD-Mitglieder mit `la`-Abstand zu CHES), 10 der 85 in r9
  als dünn markierten Personen, 10 gut belegte Gäste ohne politisches Amt. Gemischt auf 3 Dateien, damit eine
  Datei nicht verrät, warum jemand ausgewählt ist.
- **Verblindete Recherche** durch drei Claude-Instanzen mit Websuche, ohne Zugriff auf Datenbank, Seite oder frühere
  Werte ([`instructions.md`](instructions.md)). Je Person 36 Thesen aus
  [`../research/FRAGENKATALOG.md`](../research/FRAGENKATALOG.md) (`ki` 14, `la` 14, `ur` 8), Antwort −2…+2 oder
  „open“, mit Beleg und Belegstufe. Die Richtung der Thesen auf der Achse war den Rechercheuren nicht genannt.
- **Auswertung** [`evaluate.py`](evaluate.py) nach den Regeln des Katalogs (Mittel der beantworteten Thesen, mindestens
  3); Ergebnis je Person in [`scores.json`](scores.json).

## Ergebnisse

**Abdeckung.** Beantwortete Thesen je Person und Achse, im Mittel:

| Gruppe | `ki` | `la` | `ur` | Suchen je Person |
|---|---|---|---|---|
| Lückenfälle (Politiker) | 4,2 | 2,5 | 3,4 | 16 |
| dünn belegt | 0,6 | 0,3 | 0,5 | 12 |
| gut belegt, ohne Amt | 1,3 | 0,9 | 1,1 | 13 |

Bei 20 der 30 Personen ergibt der Katalog auf keiner der drei Achsen einen Wert. Auch für Gäste, deren Haltung gut
belegt ist (Birgit Mahnkopf, Kimberlé Crenshaw, Hans Jessen, Vince Ebert), findet die Recherche fast keine Antwort:
Sie äußern sich zu ihren Themen und in Podcasts, nicht zu Vermögensteuer, Rentenniveau oder Vorratsdatenspeicherung.
Die Gesamteinordnung von r9 erfasst diese Gäste über ihr Gesamtprofil, der Katalog nicht.

**Übereinstimmung mit r9** (wo beide einen Wert haben):

| Achse | Paare | r | Steigung | mittl. \|Δ\| | \|Δ\| ≥ 0,5 |
|---|---|---|---|---|---|
| `lr` | 15 | 0,91 | 1,24 | 0,34 | 5 |
| `ki` | 8 | 0,85 | 1,15 | 0,54 | 5 |
| `la` | 6 | 0,59 | 0,99 | 0,58 | 4 |
| `ur` | 4 | 1,00 | 0,98 | 0,08 | 0 |

- **`ur` stimmt fast genau** (Wadephul, Kiesewetter, Drewermann, Djir-Sarai) und füllt Lücken: Scholz +1,0,
  Gerhard Schindler +0,7, Uwe Boll −1,7 haben in r9 keinen `ur`-Wert.
- **`ki` und `la` werden gestreckt.** Mit drei bis sieben Antworten zu den umstrittensten Thesen liegen die Werte weiter
  außen als die Gesamteinordnung: Lindner `ki` +1,6 (r9 +1,1, FDP +1,0), Dürr +1,9, Djir-Sarai `la` +1,0 (r9 −0,2,
  FDP −0,7). Bei Djir-Sarai bestehen die drei `la`-Antworten nur aus Migrationsthesen; Bürgerrechte, die die FDP auf
  `la` liberal machen, kommen nicht vor. Der Katalog misst also, **welche Thesen öffentlich verhandelt werden**, nicht
  die ganze Achse.
- **Die Themen sind ungleich besetzt.** Am häufigsten beantwortet: Taurus/Waffen (13), Wehrpflicht (11),
  Schuldenbremse (9), Verhandlungen (9), Zurückweisung (8). Nie oder fast nie: Bürgerversicherung, Vorratsdaten,
  härtere Strafen, Regierungsmacht über Gerichte (je 0), Einbürgerung, Leitkultur, Polizeibefugnisse (je 1).
- **Belege:** 78 von 148 Antworten stützen sich auf Medienberichte (Stufe 4), 58 auf eigene Aussagen (Stufe 2), keine
  auf eine abweichende Abstimmung (Stufe 1). Die Konfidenzregel „hoch“ (zwei Belege der Stufe 1–2) greift dadurch
  kaum.
- **`lr` aus Partei plus Abweichung** übernimmt die Streckung: Djir-Sarai +1,6, Spahn +1,2, Scholz −1,3.

**Wiederholbarkeit:** Kimberlé Crenshaw wurde versehentlich zweimal recherchiert (die zweite Zeile liegt in
[`results/stray_crenshaw.jsonl`](results/stray_crenshaw.jsonl)); beide Durchgänge kamen auf dieselben zwei Antworten.
Mehr lässt sich zur Streuung aus dem Pilot nicht sagen.

**Grenzen.** 30 Personen, eine Modellfamilie, eine Recherche je Person. Die Suchen stießen an Grenzen der Sitzung
(Suchbudget, Nutzungslimit), drei Personen bekamen weniger als 12 Suchen. Viele Verlagsseiten verweigerten den Abruf.

## Empfehlung

1. **Nicht als Rechenweg für die Kernachsen übernehmen.** Der Katalog erfasst die Mehrheit der Gäste nicht und streckt
   die Werte derer, die er erfasst. Die Gesamteinordnung nach `INSTRUCTIONS_R9.md` bleibt das Verfahren. Teil 5 des
   Plans (Fragen im Datenmodell) entfällt.
2. **Als Prüfliste für Berufspolitiker verwenden.** Wer ein Mandat oder Amt hat, wird bei der Recherche durch die
   Thesen geführt; die Antworten werden als Positionen (`stances`) mit These gespeichert und begründen die
   Gesamteinordnung. So werden Lücken wie Spahns `ki` und Scholz' `ur` sichtbar und gefüllt.
3. **`ur`-Thesen behalten.** Sie decken die Achse ab und treffen die bisherigen Werte; sie eignen sich als feste
   Checkliste für die nächste `ur`-Recherche.
4. **Katalog überarbeiten:** nie beantwortete Thesen streichen (ki-11, la-06, la-08, la-14) oder durch öffentlich
   verhandelte ersetzen; die Wehrpflicht (la-10) gehört zur Achse Falke–Taube, an der gerade gearbeitet wird, nicht zu
   `la`.
