# Publikationen: was übernommen wurde und was nicht

`accepted.json` enthält die 249 Werke, die in den Texten der dritten Recherche-Runde (Identität, Begründung,
Anmerkung, geprüfte Fakten) ausdrücklich der jeweiligen Person zugeschrieben werden. Es wurde nichts
nachrecherchiert: Fehlende Jahre und Verlage fehlen auch im Datensatz. Geladen mit
`python3 db.py publications archive/publications/accepted.json` (bereits Vorhandenes wird übersprungen).

Nicht übernommen:

| Erwähnung                                                                                                                                                                          | Grund                                   |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------- |
| Kolumnen, Newsletter, Podcasts, YouTube-Kanäle („Post von Kazim“, „Im Zweifel links“, „Jetzt erst recht(s)“, „Checkpoint“, „Savage Love“, „Die Mensch-Maschine“, „Machtwechsel“ …) | laufende Formate, keine einzelnen Werke |
| „Manifest für Frieden“, SPD-„Manifest“, „Hamburger Appell“                                                                                                                         | Aufrufe mit vielen Unterzeichnern       |
| „Die Weltbühne“ (Behzad Karim Khani)                                                                                                                                               | Herausgeberschaft einer Zeitschrift     |
| „Anti-Fascist Economics“, „Die Nord-Stream-Sprengung“, „Das Gespräch der Geschlechter“, „Wir werden nicht unterwürfig geboren“                                                     | Übersetzungen schon aufgenommener Werke |
| Russlands Zukunft ist der Abstieg (Andrey Gurkov)                                                                                                                                  | nur angekündigt                         |
| Mariam Lau: Merkel-Buch (2009) und ähnliche Hinweise auf „weitere Bücher“                                                                                                          | ohne Titel erwähnt                      |
| Seriennamen („Klar“, „Uncovered“, „Am Puls“)                                                                                                                                       | Sendereihen                             |

Mitwirkende, die nicht in der Datenbank sind (z. B. Elmar Altvater, Adam Tooze), sind nicht verknüpft.
Bei „Riefenstahl“ (Sandra Maischberger) ist die Rolle Produktion, nicht Regie; bei „Liebe ist halal“ und
„Yemen and the Search for Stability“ Herausgeberschaft.
