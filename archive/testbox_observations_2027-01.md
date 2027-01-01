# Beobachtungen beim Testlauf mit cargo xtask (Januar 2027)

Arbeitsbereich `testbox/`: Kopie der echten Daten (drei Podcasts), dazu „Alles gesagt?“ (ZEIT, Feed
https://feeds.simplecast.com/Y_bRXaw2, Folgen 2025–2026) und erfundene, an echte Fälle angelehnte Szenarien.

Legende: **behoben** = gleich im Code geändert, **Idee** = naheliegende nächste Funktion, **Hinweis** = beobachtet, offen.

## Beim Bau und ersten Test

- **behoben** `cargo xtask` ging nur in `web/` (Alias in `web/.cargo/config.toml`). Jetzt auch im Hauptverzeichnis.
- **behoben** `rzcore` zählte nach dem Laden jede bekannte Tabelle; eine Tabelle, die ein älterer Export nicht kennt
  (`round`), brach das Laden ab. Das hätte auch die Website mit altem Export getroffen.
- **behoben** Standarddatum einer Runde war Mitternacht des Tages und kollidierte mit einer Runde vom selben Tag (r11).
  Jetzt die aktuelle Zeit.
- **behoben** `podcast fetch` mit `--file`: Protokoll schlug fehl, weil das Verzeichnis fehlte (die Folgen waren da schon
  geschrieben, die Meldung war also irreführend).
- **behoben** Podigee-Feeds haben ein leeres `<description>` und den Text in `content:encoded`; das Leere gewann.
- **behoben** Ein frischer Arbeitsbereich meldete sofort „Export weicht ab“. `init` schreibt jetzt einen leeren Export.
- **behoben/Idee** Es gab keinen Weg, einen Testbereich mit den echten Daten anzulegen: `init --with-data`.
- **Hinweis** Der erste Bau dauert gut 3 Minuten (SurrealDB), danach Sekunden. Laden der echten Daten: etwa 2 s je Befehl.
- **Hinweis** `--help` mischt Deutsch (Beschreibungen, Meldungen) und Englisch (Befehlsbeschreibungen aus dem Code).

## Alles gesagt?

- Die Apple-Suche (`itunes.apple.com/search`) lieferte die Feed-URL sofort; die Websuche nicht.
  **Idee:** `podcast find NAME` über diese Schnittstelle.
- **Hinweis** Nach `podcast add … --feed URL` schlug die Meldung trotzdem `fetch --url FEED` vor.
- **behoben** `round new` stürzte bei manchen Namen ab: der Zufallswert (Seed) war größer, als TOML speichern kann.
  Im ersten Test (Name „t1“) war er zufällig klein genug.
- Gästelisten: 54 Folgen in zwei Paketen, je ein Bearbeiter, unter einer Minute. 78 Namen, 12 bekannt, 26 markiert.
  Die Markierungen „unsicher“ waren alle berechtigt: Pseudonym (Brandon Q. Morris = Matthias Matting), T. C. Boyle mit
  vollem Namen, Publikum nur mit Vornamen, „Lektorinnen von Sebastian Fitzek“, eine Sonderfolge aus Archivausschnitten
  mit zehn früheren Gästen, eine Ersatz-Gastgeberin, ein Hörtipp für einen Merz-Podcast.
- **Hinweis** „ähnlich“ (gleicher Nachname) war in 8 von 8 Fällen falsch (Joschka Fischer ≈ Birgit Fischer, Markus
  Gabriel ≈ Sigmar Gabriel). **Idee:** erst bei gleichem Vornamen-Anfangsbuchstaben oder kleinem Abstand des ganzen
  Namens markieren.
- **Idee** Pseudonyme als Alias speichern (`--edit NAME --alias PSEUDONYM`), damit der Name der Folge später wieder
  gefunden wird. Jetzt geht das Pseudonym verloren.
- **Idee** Entscheidungen für eine ganze Folge auf einmal (`decide GUID/* --reject`), z. B. für die Archiv-Sonderfolge.
- **behoben** Recherche-Pakete zeigten nur den Folgentitel. Die Beschreibung nennt Beruf und Herkunft und trennt
  Namensvettern; jetzt stehen ihre ersten 400 Zeichen dabei.
- **Idee** Zusatzanweisungen für eine Runde gingen nur durch Bearbeiten von `instructions.md` (`round new --extra DATEI`).
- **Idee** Aufträge als Datei (`round prompt --write`): für 18 Pakete je einen Subagenten zu starten, ist mit Dateien
  einfacher als mit 10 KB Text je Aufruf.
- **Hinweis** Verblindung: `hide-values` entfernt Zahlen, aber nicht relative Verortungen wie „leicht links vom
  Grünen-Wert“ oder „bewusst null“. Die Neueinordnung in r15 ist dadurch nur teilweise blind.

## Szenario Textrunde r14: „rechts vom CDU-Wert“ auf die Achse beziehen

- Ein Bearbeiter, 8 Personen, unter einer Minute. 8 Änderungen, 3 markiert (alle „unsicher“), 5 übernommen.
  Die Unsicherheiten waren echte Ermessensfragen (Etikett „linksliberal“ mit ändern? Zusammenziehen zu
  „ordnungskonservativer als …“?), die Durchsicht war in zwei Minuten erledigt. So war r11 gedacht.
- **behoben** Entscheidungen einer durchsehenden Instanz (`--by agent`) sahen aus wie automatisch übernommene
  Bearbeiter-Begründungen, und deren Begründung ging verloren. Jetzt `by: worker` (Bearbeiter, ohne Markierung
  übernommen) getrennt von `agent` (durchsehender Agent) und `human`.
- **behoben** Schemaänderungen wirkten erst beim zweiten Befehl: geladen wurde mit der Kopie im Export, und
  `DEFINE … IF NOT EXISTS` überschreibt nichts. Jetzt lädt xtask die Daten gleich mit dem Schema des Arbeitsbereichs.
- **Hinweis** Kopfzeile der Durchsicht ohne Regeln: „0 Änderungen durch Regeln ()“.
- **Idee** Bei gleichlautender Begründung vieler Änderungen („Richtungsangabe auf die gemeinte Achse bezogen …“) wäre
  eine Sammelansicht je Begründung lesbarer als eine Liste je Person.

## Szenario r15: verblindete Neubewertung (8 Personen)

- **Befund, wichtig** Die Verblindung hält nicht. `hide-values` entfernt die Wertfelder, aber die Begründungstexte
  nennen die alten Werte weiter: „bisher +1,5“ (Blind-Audit-Vermerke), „leicht links vom Grünen-Wert“,
  „Liberal–autoritär bewusst null“. Der Bearbeiter hat sich daran orientiert („Die alte Begründung setzte bewusst
  0,0“). Ergebnis: mittlere Abweichung 0,02–0,3, r = 0,98–1,00. Das misst Abschreiben, kein Rauschen.
  Vorschlag: für Neubewertungen nur `stances` (mit Quellen) und Identität zeigen, die Begründung ganz weglassen;
  oder `hide-values` auch Zahlen, „bisher …“ und Parteiwert-Vergleiche aus dem Text tilgen lassen (fehleranfällig).
  Die Blind-Prüfung aus r10 (2a92604) sollte man daraufhin ansehen: ob sie die Begründungen zu sehen bekam.
- **neu** `round compare NAME`: alt gegen neu je Person und je Achse (n, mittlere Abweichung, Verschiebung, r),
  auch nach `compare.txt`. Hat den Befund oben in einer Sekunde sichtbar gemacht.
- **neu** `round drop NAME --reason …`: Runde schließen ohne Einspielen; `status` zählt sie nicht mehr als offen,
  `apply` verweigert. r15 damit verworfen.
- **Hinweis** 16 × „Zahlen fehlen“ und 16 × „ohne Begründung“: der Bearbeiter hat die Begründungen neu geschrieben,
  ohne dass die Neubewertung das verlangt. Für `rescore` sollte der Auftrag sagen, ob der Text neu geschrieben
  werden darf.

## Nutzungslimit mitten in der Runde

- Alle 21 Bearbeiter parallel liefen nach ~3 Minuten in das 5-Stunden-Limit. Die Forscher hörten sauber auf und
  schrieben keine halben Zeilen (14 von 53 Personen fertig); `round check` zeigte genau, wer fehlt, und der Auftrag
  („mach bei der ersten fehlenden Person weiter“) machte das Fortsetzen trivial. Das Format hat sich bewährt.
- **Idee** Parallelität begrenzen: `round prompt --write` könnte eine empfohlene Zahl gleichzeitiger Bearbeiter
  nennen; tiefe Recherche (≥ 5 Quellen je Person) kostet viel mehr als eine Textrunde.

## Szenario r13: Ämter aktualisieren (Klingbeil, Reiche, Wadephul, Weimer, Spahn)

- **Befund** Der Auftrag „nur Ämter aktualisieren“ steht im Ziel, aber eine `research`-Runde erlaubt alle Felder, und
  der Bearbeiter hat alles neu gefasst: Werte, Begründungen (bis 60 % kürzer), Quellen (Klingbeil: 19 entfallen),
  Reiches Taube–Falke-Wert gestrichen. 56 Änderungen statt ~10. Die Markierungen haben das zuverlässig gezeigt.
- **Idee, wichtig** `round new … --fields identity,affiliation`: die Runde nimmt nur diese Felder an; andere
  Änderungen sind Formfehler in `round check`, und der Auftrag nennt die Felder ausdrücklich.
- **neu** `round decide` nimmt Muster: `'*.identity'`, `'lars_klingbeil.*'`. Damit: Identität und Zugehörigkeit
  angenommen, alles andere mit einer Begründung abgelehnt, drei Befehle statt 56.
- **Stolperfalle, behoben** `lars_klingbeil.*` hat die eben angenommene Identität wieder abgelehnt (die letzte
  Entscheidung gilt). `decide` sagt jetzt, welche früheren Entscheidungen es ersetzt.
- **Hinweis** `round review --json` gibt nur Zahlen, nicht die Liste der Änderungen; für ein Werkzeug darüber wäre
  die Liste (id, field, flags, before, after) nützlich.
- r13 ist gebaut, aber noch nicht eingespielt: erst r12 (enthält Klingbeil, Reiche, Weimer), dann soll r13 an der
  Konfliktprüfung scheitern.

## Fortsetzen nach dem Limit: halbe Tiefe bleibt stehen

- Fünf Zeilen in r12 wurden vor der Pause mit weniger Quellen als verlangt geschrieben (Ostermeier, Wenders,
  Lau, Schulz, Reiche) und danach nicht nachgearbeitet, weil der Auftrag sagt „mach bei der ersten fehlenden
  Person weiter“. Die Bearbeiter haben es ehrlich in `unsure` vermerkt, aber `round check` sieht es nicht.
- **Idee** Ein Feld `complete: false` (oder `unsure` mit `field: "*"`) im Ergebnis, das `round check` als offen
  zählt und `round prompt` beim Fortsetzen neu vergibt. Alternativ eine Mindestzahl Quellen je Runde
  (`round new --min-sources 5`), die `check` prüft.

## Szenario r12: Tiefenrecherche Alles gesagt? (53 Gäste, 18 Pakete)

- 53 Personen, 527 Änderungen. Für die 10 schon eingeordneten Gäste ist r12 eine **unabhängige Gegenprobe**
  (die Forschungsansicht zeigt keine Werte): mittlere Abweichung 0,06 (kollektivistisch–individualistisch) bis
  0,27 (Ukraine–Russland), r = 0,98–1,00. Das ist der erste belastbare Hinweis, dass die Einordnungen
  reproduzierbar sind, anders als r15. Größte Abweichung: Wagenknecht Ukraine–Russland −1,6 → −1,0 (auf −1,5
  entschieden, mit Begründung).
- **behoben** `round check` prüfte die Positionen nicht; 15 × „Achse ohne Wert“ kam erst in der Durchsicht als
  „Datensatz ungültig“. Jetzt meldet `check` sie mit Lösungshinweis. Formfehler behoben und in
  `rounds/r12/formfixes.md` vermerkt (Achse auf null, Inhalt unverändert).
- **behoben** 237 × „ohne Begründung“ auf evidence/note/verified/sources/stances: diese Felder *sind* die Begründung.
  In Forschungs- und Neubewertungsrunden nicht mehr markiert (in Textrunden weiter). 431 → 236 Markierungen.
- **behoben** Danach scheiterte `apply` am Schema (decision.reason darf nicht leer sein), mit der Meldung „The query
  was not executed due to a failed transaction“, ohne Ursache. `apply` nennt jetzt die fehlschlagende Anweisung.
- **Hinweis** 205 × „Bearbeiter unsicher“: der Tiefenauftrag lädt zu Zweifeln ein, fast jeder Wert hat einen.
  Bei neuen Personen ist das Information, keine Warnung. Idee: `unsure` mit Stufe (Rundung/Abwägung gegen
  fehlender Beleg), nur Letzteres markieren.
- **Befund** Forschung ersetzt bei bekannten Personen den Datensatz, statt ihn zu ergänzen: alte Quellen entfallen
  (Klingbeil 22 → 15), weil der Bearbeiter sie nicht sieht. Gewollt für die Unabhängigkeit, aber Belege gehen aus
  der aktuellen Einordnung verloren (in der Historie bleiben sie). Idee: nach dem Einspielen eine optionale
  Zusammenführung der Quellen, oder die alten Quellen (ohne Werte) in die Ansicht geben.
- **Hinweis** Zwei Bearbeiter wichen nach dem Limit auf `curl` aus (Wikipedia, abgeordnetenwatch, freitag.de, PDFs).
  Der Auftrag sagt nicht, welche Wege erlaubt sind.
- **Hinweis** Sieben Zeilen vor der Pause mit wenig Tiefe (Ostermeier, Wenders, Lau, Schulz, Reiche, Falcke, Cheema).

## Konflikt: r13 nach r12

- `apply r13` verweigerte korrekt mit drei Konflikten (Klingbeil, Reiche, Weimer: „Einordnung hat sich seit Beginn
  der Runde geändert (r12)“) und schrieb nichts. Der Hinweis „Runde neu aufsetzen“ war zu grob.
- **neu** `round rebase NAME`: nimmt den aktuellen Stand als neue Grundlage; Änderungen dieser Personen sind markiert
  („Stand hat sich während der Runde geändert“).
- **behoben** Nach dem rebase galten die alten Entscheidungen weiter (gefällt gegen die verworfene Grundlage),
  nur eine Änderung war offen. Jetzt verfallen Entscheidungen zu Personen, deren Grundlage sich geändert hat;
  34 Änderungen wieder offen, neu entschieden: r12 bleibt, nur Klingbeils Kandidaturverzicht und Weimers
  Treuhänder-Angabe aus r13 übernommen.

## Nacharbeit r16 (sieben verkürzte Zeilen aus r12)

- `round new … --person … --extra tiefe.md` und `round prompt --write`: Anlegen bis Aufträge in drei Befehlen, ohne
  Handarbeit an `instructions.md`. Drei Bearbeiter, ~10 Minuten.
- Ergebnis: Lau verliert zwei schwach belegte Werte (Taube–Falke, Ukraine–Russland → null), Reiche gewinnt Belege
  (17 Quellen). Nacharbeit lohnt sich; ohne `unsure` der Bearbeiter wäre sie nicht aufgefallen.
- **behoben (Anleitung)** Dieselben Formfehler (Achse ohne Wert) wieder bei zwei Bearbeitern: die Anleitung sagte
  nicht, dass eine Position mit Achse einen Wert braucht. Regel in `INSTRUCTIONS_R10.md` ergänzt.

## Zusammenfassung: nächste Funktionen nach Nutzen

1. Blind-Neubewertung wirklich verblinden (Begründungstexte nicht zeigen): sonst misst `rescore` nichts.
2. `round new --fields …`: eine Runde nur für bestimmte Felder (Ämter-Aktualisierung).
3. Unvollständige Zeilen kennzeichnen (`complete: false`), damit `check` und das Fortsetzen sie erfassen.
4. `unsure` mit Stufe (Rundung vs. fehlender Beleg), damit Tiefenrecherche nicht 200 Markierungen erzeugt.
5. Alte Quellen in die Forschungsansicht (ohne Werte), damit Neurecherche Belege ergänzt statt ersetzt.
6. `review --json` mit der Liste der Änderungen; Sammelansicht gleicher Begründungen.

## Umsetzung der Vorschläge (Januar 2027)

- **Feeds** aller vier Podcasts mit Herkunft (`podcast.feeds`: url, found_via, checked_at); alle guids der Daten
  im jeweiligen Feed gefunden. {ungeskriptet} hat guids in CDATA, xtask liest sie richtig.
- **Blind r17** (Wiederholung von r15, Ansicht nur Identität, Quellen, Positionen ohne Achse/Wert): mittlere
  Abweichung 0,06–0,23 je Achse (r15 mit Leck: 0,02–0,30), r = 0,97–1,00. Misst die Streuung des Urteils aus
  denselben Positionen, nicht die der Recherche; dafür ist r12 (Neurecherche, 0,06–0,27) die bessere Zahl.
  Die früheren Blind-Audits (Kernachsen r10, Ukraine/Israel Dez. 2026) waren sauber: eigene Webrecherche,
  Eingabe nur Name, Beschreibung, Folgen; ihre „bisher …“-Vermerke entstanden erst danach.
- **Felder r18** (Wiederholung von r13 mit `--fields identity,affiliation`): 10 Änderungen statt 56, keine
  Werte, Belege oder Quellen angetastet. Der Bearbeiter wollte Quellen angeben und durfte nicht; jetzt ergänzt eine
  feldbeschränkte Forschungsrunde `sources` (Vereinigung, nichts entfällt). **Hinweis** Zweifel an unveränderten
  Feldern erzeugen Markierungen („unverändert; bestätigt …“); das ist eher Protokoll als Frage.
- **Zweifel mit Stufe**: Schätzung an einer Kopie von r12 (Stufe per Muster nachgetragen): nur 26 von 212 Zweifeln
  sind Abwägungen zwischen belegten Werten; die meisten betreffen wirklich Belege (Seite nicht geöffnet, nur
  indirekt, nur Wikipedia). Die Stufe nimmt also wenig Lärm weg, macht die verbleibenden Markierungen aber sicher
  relevant. Wirkung erst, wenn Bearbeiter `level` selbst setzen.
- **Unvollständige Zeilen, Mindestquellen**: offline getestet (`complete: false` zählt als offen mit Grund,
  `--min-sources` warnt).
