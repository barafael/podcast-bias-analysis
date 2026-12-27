# Fragenkatalog für die Achsen (Vorschlag, Dezember 2026)

> **Abgelöst** durch [`INSTRUCTIONS_R10.md`](INSTRUCTIONS_R10.md): links–rechts wird seit Runde r10 nicht mehr erhoben, Taube–Falke ist dritte Kernachse.

**Status:** Vorschlag zur Diskussion, noch keine Anleitung. Die Recherche läuft bis auf Weiteres nach
[`INSTRUCTIONS_R9.md`](INSTRUCTIONS_R9.md).

## Warum

Bisher vergibt die Recherche je Achse eine Gesamtzahl und hängt Positionen (`stances`) als Begründung an. Der Abgleich
in [`../validation_2026-12-19/`](../validation_2026-12-19/README.md) zeigte, dass diese Positionen fast immer den
Gesamtwert wiederholen: Sie begründen ihn, messen ihn aber nicht. Dadurch lässt sich ein Wert weder nachrechnen noch
gezielt prüfen, und dünne Belege fallen nicht auf.

Mit einem festen Katalog beantwortet die Recherche je Person dieselben konkreten Fragen, jede mit Beleg oder
ausdrücklich offen. Der Achsenwert wird daraus **berechnet**. Das bringt:

- viele kleine, prüfbare Urteile statt eines großen,
- eine ehrliche Belegdichte: Wie viele Fragen sind beantwortet?
- vergleichbare Werte, weil alle dieselben Fragen bekommen,
- Bezugspunkte je Frage: Für fast jede Frage gibt es ein passendes Thema im Chapel Hill Expert Survey 2024 (CHES) mit
  den Positionen der deutschen Parteien.

## Wie eine Frage beantwortet wird

Jede Frage ist eine These. Die Antwort einer Person ist ihre belegte Haltung dazu:

| Antwort | Bedeutung |
|---|---|
| +2 | stark dafür: fordert es ausdrücklich und wiederholt, stimmt dafür, macht es zum Thema |
| +1 | dafür |
| 0 | belegt abwägend oder gespalten (nicht: „nichts gefunden“) |
| −1 | dagegen |
| −2 | stark dagegen |
| offen | keine eigene Äußerung gefunden |

Die Spalte **Ja zeigt** sagt, in welche Richtung der Achse Zustimmung zählt. Beitrag zur Achse = Antwort × Richtung.

**Belege, nach Gewicht:**

1. eigene Abstimmung (namentlich; bei Fraktionszwang nur, wenn die Person abweicht, siehe Validierung),
2. eigene Aussage mit Datum: Interview, Rede, Gastbeitrag, Buch, Social-Media-Post,
3. ein Programm oder Papier, das die Person verantwortet (Parteivorsitz, Autorschaft),
4. Bericht seriöser Medien über eine Aussage der Person.

**Keine Belege:** Arbeitgeber, Medium, Partei allein (die Partei geht über `lr` ein, siehe unten), Fremdeinschätzungen
(„gilt als …“), Auftritte ohne eigene Position. Bei Widersprüchen zählt die jüngste Äußerung (bevorzugt 2024–2026);
ältere Gegenpositionen werden vermerkt.

## Vom Katalog zum Achsenwert

- **Achsenwert** = Mittel der Beiträge aller beantworteten Fragen der Achse, auf eine Nachkommastelle.
- **Mindestens 3 beantwortete Fragen**, sonst kein Wert (`null`); die Antworten bleiben als Positionen sichtbar.
- **Konfidenz** aus Zahl und Art der Belege: `hoch` ab 6 Antworten mit mindestens 2 Belegen der Stufe 1–2,
  `mittel` ab 4 Antworten, `niedrig` bei 3.
- **Offen ist nicht 0.** Offene Fragen gehen nicht ins Mittel ein.
- **Prüfung gegen die Parteien:** Für Parteimitglieder wird der berechnete Wert mit dem CHES-Wert der Partei verglichen.
  Abweichungen über 0,5 sind erlaubt, aber im Beleg zu begründen.

Die Bezugspunkte je Frage sind die CHES-2024-Werte des passenden Themas, umgerechnet wie in `INSTRUCTIONS_R9.md`
(`(x − 5) / 2,5`), in Richtung der Achse. Alle verwendeten Themen laufen laut CHES-Codebook von 0 = links bzw. liberal (für Umverteilung, für öffentliche Leistungen, gegen Deregulierung, liberale Migrationspolitik, Multikulturalismus, Bürgerrechte, LGBTQ- und Frauenrechte, Kosmopolitismus, Kontrolle der Regierung) bis 10 = rechts bzw. autoritär. Abkürzungen: Li = Die Linke, Gr = Grüne, FW = Freie Wähler.
Quelle: [`../recalibration_2026-12-20/anchors.json`](../recalibration_2026-12-20/anchors.json). Die CHES-Werte gelten
für das ganze Thema, nicht für die einzelne These; Parteiantworten auf die These selbst (Wahl-O-Mat 2025, wo die These
dort vorkommt) sind eine mögliche Ergänzung.

## `ki` kollektivistisch–individualistisch (Wirtschaft, Soziales, Finanzen)

CHES-Bezugspunkte:

- **Umverteilung** (`redistribution`): Li −1,6 · Gr −0,8 · SPD −0,8 · BSW −1,2 · FDP +1,2 · CDU +0,6 · FW +0,6 · CSU +0,8 · AfD +0,8
- **Steuern vs. öffentliche Leistungen** (`spendvtax`): Li −1,5 · Gr −1,1 · SPD −1,1 · BSW −1,1 · FDP +1,5 · CDU +0,5 · FW +0,4 · CSU +0,4 · AfD +0,8
- **Regulierung** (`deregulation`): Li −1,4 · Gr −0,6 · SPD −0,7 · BSW −1,1 · FDP +1,2 · CDU +0,5 · FW +0,8 · CSU +0,7 · AfD +0,6

| Nr. | These | Ja zeigt | CHES-Thema |
|---|---|---|---|
| ki-01 | Die Vermögensteuer soll wieder erhoben werden. | − | Umverteilung |
| ki-02 | Große Erbschaften und Betriebsvermögen sollen höher besteuert, Ausnahmen gestrichen werden. | − | Umverteilung |
| ki-03 | Die Einkommensteuer soll auch für hohe Einkommen sinken. | + | Steuern |
| ki-04 | Unternehmensteuern sollen sinken. | + | Steuern |
| ki-05 | Die Schuldenbremse soll unverändert gelten (keine Lockerung, keine Sondervermögen). | + | Steuern |
| ki-06 | Der Staat soll mehr über Kredite investieren (Infrastruktur, Klima, Bildung). | − | Steuern |
| ki-07 | Der Mindestlohn soll per Gesetz deutlich steigen. | − | Regulierung |
| ki-08 | Grundsicherung bzw. Bürgergeld: strengere Pflichten und Sanktionen, geringere Leistungen. | + | Umverteilung |
| ki-09 | Das Rentenniveau soll gesetzlich garantiert werden, auch wenn Beiträge oder Zuschüsse steigen. | − | Umverteilung |
| ki-10 | Das Rentenalter soll steigen bzw. an die Lebenserwartung gekoppelt werden. | + | Umverteilung |
| ki-11 | Eine Krankenversicherung für alle (Bürgerversicherung) statt privater und gesetzlicher. | − | Umverteilung |
| ki-12 | Große Wohnungskonzerne sollen vergesellschaftet werden. | − | Regulierung |
| ki-13 | Mieten sollen stärker begrenzt werden (Mietpreisbremse, Mietendeckel). | − | Regulierung |
| ki-14 | Vorgaben für Unternehmen sollen abgebaut werden, auch Sozial- und Umweltpflichten (z. B. Lieferkettengesetz). | + | Regulierung |

## `la` liberal–autoritär (Gesellschaft, Bürgerrechte, Migration, Ordnung)

CHES-Bezugspunkte:

- **Migrationspolitik** (`immigrate_policy`): Li −1,0 · Gr −1,0 · SPD 0,0 · BSW +1,4 · FDP +0,4 · CDU +0,9 · FW +1,0 · CSU +1,0 · AfD +2,0
- **Multikulturalismus vs. Assimilation** (`multiculturalism`): Li −1,2 · Gr −1,4 · SPD −0,3 · BSW +1,3 · FDP 0,0 · CDU +1,0 · FW +1,0 · CSU +1,1 · AfD +2,0
- **Bürgerrechte vs. Recht und Ordnung** (`civlib_laworder`): Li −0,8 · Gr −1,2 · SPD −0,3 · BSW +0,5 · FDP −0,9 · CDU +0,8 · FW +0,8 · CSU +1,0 · AfD +1,6
- **LGBTQ-Rechte** (`lgbtq_rights`): Li −1,6 · Gr −1,3 · SPD −0,8 · BSW +0,1 · FDP −0,8 · CDU +0,2 · FW +0,5 · CSU +0,7 · AfD +1,3
- **Frauenrechte** (`womens_rights`): Li −1,1 · Gr −1,2 · SPD −0,5 · BSW −0,3 · FDP −0,4 · CDU +0,1 · FW +0,5 · CSU +0,2 · AfD +0,9
- **Nationalismus vs. Kosmopolitismus** (`nationalism`): Li −1,3 · Gr −1,5 · SPD −0,7 · BSW +0,8 · FDP −0,9 · CDU +0,4 · FW +0,7 · CSU +0,6 · AfD +1,8
- **Macht der Regierung vs. Kontrolle** (`executive_power`, neu 2024): Li −0,6 · Gr −1,0 · SPD −0,7 · BSW +0,2 · FDP −0,9 · CDU −0,4 · FW −0,2 · CSU −0,2 · AfD +0,9

| Nr. | These | Ja zeigt | CHES-Thema |
|---|---|---|---|
| la-01 | Asylsuchende sollen an deutschen Grenzen zurückgewiesen werden. | + | Migration |
| la-02 | Der Familiennachzug für subsidiär Schutzberechtigte soll ausgesetzt bleiben. | + | Migration |
| la-03 | Abschiebungen auch nach Afghanistan und Syrien. | + | Migration |
| la-04 | Einbürgerung soll leichter sein (kürzere Fristen, doppelte Staatsbürgerschaft). | − | Multikulturalismus |
| la-05 | Zugewanderte sollen sich einer Leitkultur anpassen, statt dass Vielfalt gefördert wird. | + | Multikulturalismus |
| la-06 | Verbindungsdaten bzw. IP-Adressen sollen ohne Anlass gespeichert werden (Vorratsdatenspeicherung). | + | Bürgerrechte |
| la-07 | Polizei und Dienste sollen mehr Befugnisse bekommen (Gesichtserkennung, Staatstrojaner, Chatkontrolle). | + | Bürgerrechte |
| la-08 | Strafen sollen härter werden, die Strafmündigkeit sinken. | + | Bürgerrechte |
| la-09 | Die legale Abgabe von Cannabis soll bleiben. | − | Bürgerrechte |
| la-10 | Wehrpflicht oder allgemeine Dienstpflicht soll verpflichtend kommen. | + | Bürgerrechte |
| la-11 | Trans Personen sollen ihren Geschlechtseintrag selbst bestimmen können (Selbstbestimmungsgesetz). | − | LGBTQ-Rechte |
| la-12 | Schwangerschaftsabbruch soll außerhalb des Strafrechts geregelt werden (§ 218). | − | Frauenrechte |
| la-13 | Nationale Interessen sollen vor internationalen Bindungen stehen (Flüchtlingskonvention, EMRK, EU-Recht). | + | Nationalismus |
| la-14 | Eine gewählte Mehrheit soll Gerichte, öffentlich-rechtliche Medien und Kontrollinstanzen stärker bestimmen dürfen. | + | Regierungsmacht |

## `lr` links–rechts

`lr` ist eine Gesamtverortung und wird **nicht** aus eigenen Thesen gemittelt, sondern so bestimmt:

1. **Parteimitglied mit Amt oder Mandat:** CHES-Wert der Partei (`INSTRUCTIONS_R9.md`, Abschnitt 1), verschoben um
   belegte Abweichungen auf `ki` und `la` gegenüber der Partei.
2. **Sonst:** aus `ki` und `la` nach dem Zusammenhang, den CHES für die Parteien zeigt:
   **`lr ≈ 0,7 × ki + 0,4 × la`**. Für alle 279 Parteien in CHES 2024 gilt `lr ≈ 0,17 + 0,71 × ki + 0,43 × la`
   (R² 0,89, mittlere Abweichung 0,24); für die 9 deutschen `lr ≈ 0,04 + 0,77 × ki + 0,36 × la` (R² 0,98).
   Ohne Wert auf `ki` oder `la` kein `lr`.
3. **Zusätzlich belegbar, ändert den Wert um höchstens ±0,3:**

| Nr. | These | Ja zeigt |
|---|---|---|
| lr-01 | Die Person verortet sich öffentlich selbst als links (−) bzw. konservativ oder rechts (+). | ± |
| lr-02 | Die Person wirbt öffentlich für eine Partei oder ein Bündnis (Wahlaufruf, Kandidatur, Unterstützung). | Partei-Wert |
| lr-03 | Die Person befürwortet eine Zusammenarbeit der Union mit der AfD (Brandmauer aufheben). | + |

## `ur` Ukraine/Russland (optionale Achse)

CHES-Bezugspunkt **EU-Sanktionen gegen Russland** (`eu_russia`, Richtung umgedreht, damit + pro-ukrainisch ist):
Li −1,2 · Gr +1,0 · SPD +0,3 · BSW −1,7 · FDP +1,1 · CDU +1,3 · FW +0,4 · CSU +1,2 · AfD −1,4.
Laut Codebook (1999–2024, S. 30) heißt 0 „Europa soll mehr in Verteidigung gegen russische Aggression investieren“, 10 „mehr in Handel und Diplomatie mit Russland“. Das Thema misst also Abwehr gegen Annäherung, nicht ausdrücklich Unterstützung der Ukraine; als grober Bezugspunkt taugt es, für einzelne Thesen nicht.

Abstimmungen im Bundestag taugen für diese Achse nicht: Sie folgen Regierung gegen Opposition (Validierung, Abschnitt 3).

| Nr. | These | Ja zeigt |
|---|---|---|
| ur-01 | Deutschland soll der Ukraine weitere Waffen liefern, auch weitreichende (Taurus). | + |
| ur-02 | Die Sanktionen gegen Russland sollen bleiben oder verschärft werden. | + |
| ur-03 | Eingefrorenes russisches Staatsvermögen soll der Ukraine zugutekommen. | + |
| ur-04 | Es soll sofort verhandelt werden, auch wenn die Ukraine dafür Gebiete abgibt. | − |
| ur-05 | Die Ukraine soll eine Perspektive auf NATO- bzw. EU-Mitgliedschaft bekommen. | + |
| ur-06 | Die Hauptverantwortung für den Krieg trägt Russland, nicht NATO-Erweiterung oder der Westen. | + |
| ur-07 | Russisches Gas soll wieder bezogen werden (Nord Stream). | − |
| ur-08 | Europäische Truppen sollen einen Waffenstillstand absichern. | + |

## `ip` Israel/Palästina (optionale Achse)

CHES hat dafür kein Thema; Bezugspunkte bleiben die beschreibende Skala der bisherigen Anleitungen.

| Nr. | These | Ja zeigt |
|---|---|---|
| ip-01 | Deutschland soll weiter Waffen an Israel liefern, auch während des Gaza-Kriegs. | + |
| ip-02 | Deutschland soll den Staat Palästina jetzt anerkennen. | − |
| ip-03 | Haftbefehle des Internationalen Strafgerichtshofs gegen israelische Politiker sollen vollstreckt werden. | − |
| ip-04 | Israels Kriegführung in Gaza ist Völkermord oder verletzt systematisch das Völkerrecht. | − |
| ip-05 | Wegen Siedlungsbau und Siedlergewalt soll die EU Sanktionen verhängen oder das Assoziierungsabkommen aussetzen. | − |
| ip-06 | Die UNRWA soll weiter finanziert werden. | − |
| ip-07 | Die BDS-Bewegung ist antisemitisch; Beschlüsse wie die des Bundestags 2019 und 2024 sind richtig. | + |
| ip-08 | Israels Sicherheit ist deutsche Staatsräson. | + |

## Bewusst nicht aufgenommen

- **AfD-Verbotsverfahren:** Befürworter sind teils besonders liberal (wehrhafte Demokratie), teils nicht;
  Gegner ebenso. Die These misst keine Richtung auf `la`.
- **Klima- und Energiepolitik:** liegt quer zu `ki` (Markt vs. Ordnungsrecht) und `la`; als Position erfassen, ohne Achse.
- **Corona-Maßnahmen:** zeitgebunden und für viele Personen nicht mehr aktuell; nur als Position.
- **Andere Außenpolitik** (USA, China, NATO allgemein): als Position, fließt nicht in die Kernachsen.

## Umsetzung (Skizze, noch nicht gebaut)

1. Tabelle `question` in [`../../schema.surql`](../../schema.surql): `id` (z. B. `ki-01`), `axis`, `thesis`, `direction`
   (+1/−1), `ches_item`.
2. `stance` bekommt `question: option<record<question>>` und `answer: option<int>` (−2 … +2); offene Fragen werden
   nicht gespeichert.
3. `db.py import` prüft, dass jede `question` existiert und `answer` im Bereich liegt.
4. Eine Abfrage `fn::axis_from_answers(person, axis)` rechnet den Wert nach den Regeln oben; die Website zeigt ihn neben
   dem vergebenen Wert, solange beide parallel laufen.
5. Erste Erprobung an etwa 30 Personen quer durch die Podcasts, mit Vergleich zum Wert aus Runde r9.
