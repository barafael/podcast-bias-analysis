# Prüfung der Quellen (Dezember 2026)

[`check_sources.py`](check_sources.py) ruft jeden Link der aktuellen Einordnungen und Positionen ab (2901 Links, 922
Hosts, höchstens eine Anfrage je Host gleichzeitig) und sucht gespeicherte Zitate im Seitentext. Ergebnis:
[`report.md`](report.md), Rohdaten [`links.json`](links.json). Geändert wurde nichts in der Datenbank.

## Ergebnis in Kürze

- **Links:** 2475 erreichbar, 388 verweigern Skripte (meist Verlage, nicht tot), 27 tot oder nicht erreichbar,
  11 mit anderem Fehler. Keine Einordnung stützt sich nur auf tote Links.
- **Nur Wikipedia als Beleg:** 10 Einordnungen (Liste im Bericht), darunter Jens Spahn. Wikipedia ist keine
  eigene Aussage der Person; diese Einordnungen sollten eigene Belege bekommen.
- **Zitate:** von 147 gespeicherten Zitaten 83 wörtlich gefunden, 4 teilweise, 40 nicht gefunden; der Rest war nicht
  prüfbar (Seite gesperrt, PDF, Video, Post).

## Stichprobe von Hand (21.12.2026)

- **12 tote Links** mit `curl` und Browser-Kennung erneut abgerufen: alle 12 bestätigt (404, 410 oder Server nicht
  erreichbar).
- **5 nicht gefundene Zitate** im Seitentext gesucht:
  - Olaf Scholz, „Wir müssen endlich im großen Stil abschieben“: steht nicht im verlinkten Wikipedia-Artikel. Das
    Zitat ist echt (Spiegel, Oktober 2023), die Quelle ist falsch.
  - Mathias Döpfner, „Die sollten 16 Prozent mindestens kriegen“: nicht im verlinkten Wikipedia-Artikel.
  - Alexander Graf Lambsdorff, „Zombie-Prozess“: die Seite sagt „zombiehaften Prozess“. Sinngemäß richtig, nicht
    wörtlich.
  - Florian Schroeder: die Seite sagt „Friedensschwurbler sind die wahren Kriegstreiber“; im gespeicherten Zitat fehlt
    „sind“.
  - Lars Klingbeil, „Starke Schultern müssen mehr tragen“: nicht im abrufbaren Text (11 000 Zeichen); ob der Artikel
    hinter einer Schranke weitergeht, ist offen.

Der Abgleich ist also brauchbar. „Nicht gefunden“ heißt meist: falsche oder zu allgemeine Quelle (oft Wikipedia statt
des Interviews) oder ein Zitat, das leicht umformuliert wurde. Die 40 Fälle gehören in eine Korrekturrunde: wörtlichen
Text von der Seite übernehmen oder die Originalquelle eintragen. Das ist Recherche, kein Skriptschritt.
