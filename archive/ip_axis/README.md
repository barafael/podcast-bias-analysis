# Achse `ip` (Israel/Palästina), Dezember 2026

`values.jsonl` enthält die 73 Werte, die am 15. Dezember 2026 im Worktree `ip-axis` vergeben wurden, unverändert.
`apply.py` hat sie in die Datenbank übernommen; maßgeblich ist seither die Datenbank.

- Grundlage waren allein die schon erfassten Positionen zum Thema `israel_nahost`, ohne neue Recherche.
- Dort standen die Werte an der Person und in allen Runden. Hier stehen sie nur an der jüngsten Einordnung, weil `r1` und
  `r2` diese Achse nicht erhoben haben.
- `marked` nennt die Positionen, die den Wert als Achsenangabe tragen. Positionen mit einer anderen Achse behielten diese.
- Die Werte waren nicht Teil der ursprünglichen Blind-Audits.

## Blind-Audit vom 17. Dezember 2026

Elf Personen, deren erfasste Positionen den Wert nur knapp stützten, wurden neu recherchiert, ohne dass die Prüfer die
bisherigen Werte kannten. Der weitere Nahost-Konflikt (Iran, Syrien) gehört zur Achse. Belege und Gegenbelege stehen in
`audit_blind.jsonl`. Übernommen als Runde `r4` (`build_r4.py` -> `r4.jsonl`), außer bei Ken Weinstein: Dort bleibt der
bisherige Wert, weil die gefundenen Belege von 2014 bis 2016 stammen. Die übrigen 62 Werte sind nicht auditiert.

| Person             | bisher | Audit | Konfidenz |
| ------------------ | ------ | ----- | --------- |
| Ahmad Mansour      | +0,8   | +1,2  | hoch      |
| Catherine Royle    | −0,8   | offen | —         |
| Danial Ilkhanipour | +0,8   | +1,0  | mittel    |
| Düzen Tekkal       | +0,3   | +0,8  | mittel    |
| Gerhard Conrad     | +0,2   | +0,7  | mittel    |
| Hazim Lulu         | −0,8   | offen | —         |
| Kenneth Weinstein  | +0,2   | +1,2  | niedrig   |
| Mazen El-Danaf     | −0,8   | offen | —         |
| Michel Abdollahi   | −0,6   | −0,8  | mittel    |
| Nico Lange         | +0,2   | +0,7  | mittel    |
| Norbert Röttgen    | +0,5   | +0,4  | hoch      |

Offen: Die Auftritte von Hazim Lulu und Mazen El-Danaf bei Jung & Naiv wurden nicht angehört.
