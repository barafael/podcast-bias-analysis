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
bisherige Wert, weil die gefundenen Belege von 2014 bis 2016 stammen. Die übrigen 62 Werte prüft das zweite Audit unten.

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

## Zweites Blind-Audit vom 17. Dezember 2026

Die übrigen 62 Personen, acht Prüfer ohne Einsicht in die bisherigen Werte. Anleitung:
`audit_blind_2_instructions.md`, Ergebnisse mit Belegen: `audit_blind_2.jsonl`.

Bei 60 Personen mit Auditwert: r = 0,94, mittlere Abweichung 0,35 Punkte. 46 weichen höchstens 0,4 ab, 14 um 0,5 oder mehr,
fünf davon mit anderem Vorzeichen. Zwei blieben offen.

Übernommen als Runde `r6` (`build_r6.py` -> `r6.jsonl`) sind nur sechs Werte mit großer Abweichung, deren zentrale Quellen
zusätzlich geprüft wurden. Sonst gelten die bisherigen Werte weiter:

- Die Prüfer sollten die ganze Skala nutzen und werteten im Schnitt kräftiger (mittlerer Betrag 1,18 statt 0,95). Gleiche
  Richtung mit höherem Betrag ist deshalb kein Beleg für einen falschen Wert.
- Das gemeinsame Kontingent von 200 Websuchen war vorzeitig erschöpft. Viele Suchen nach Gegenbelegen fanden nicht statt.

**Vorläufig, erneut zu prüfen:** Nina Maleika und Benjamin Düsberg (offen); Ai Weiwei, Oliver Pocher, Deniz Yücel, Nadia
Zaboura, Michal Halev, Mohammad Abuajwa, Tankred Stöbe und Ronen Steinke (niedrige Konfidenz); Götz Aly, Stephan Detjen und
Arafat Abou-Chaker (nur über kritische oder parteiische Medien belegt).

| Person               | bisher | Audit | Konfidenz | übernommen |
| -------------------- | ------ | ----- | --------- | ---------- |
| Ai Weiwei            | −0,8   | −0,8  | niedrig   |            |
| Ami Ayalon           | −0,4   | −0,5  | mittel    |            |
| Anat Saragusti       | −0,8   | −1,1  | mittel    |            |
| Annalena Baerbock    | +0,4   | −0,2  | mittel    | ja         |
| Arafat Abou-Chaker   | −1,8   | −1,7  | mittel    |            |
| Behzad Karim Khani   | −1,0   | −1,2  | mittel    |            |
| Benjamin Düsberg     | −0,4   | offen | —         |            |
| Bijan Djir-Sarai     | +1,0   | +1,6  | hoch      |            |
| Bodo Ramelow         | −0,2   | +0,9  | mittel    | ja         |
| Christoph Safferling | −0,4   | −0,6  | mittel    |            |
| Daniel Gerlach       | −0,3   | −0,7  | mittel    |            |
| Deniz Yücel          | +0,4   | +0,6  | niedrig   |            |
| Dorothea Schupelius  | +1,0   | +1,0  | mittel    |            |
| Dror Etkes           | −1,5   | −1,6  | hoch      |            |
| Gabor Steingart      | +0,2   | −0,8  | mittel    | ja         |
| Gideon Sa'ar         | +2,0   | +2,0  | hoch      |            |
| Gregor Gysi          | −0,1   | −0,1  | mittel    |            |
| Götz Aly             | +0,6   | +1,0  | mittel    |            |
| Hamed Abdel-Samad    | +0,3   | −1,3  | hoch      | ja         |
| Hüseyin Doğru        | −1,8   | −1,9  | hoch      |            |
| Irene Khan           | −0,8   | −1,5  | hoch      |            |
| Isabel Cademartori   | −0,8   | −1,0  | hoch      |            |
| Jakob Augstein       | −0,8   | −1,2  | mittel    |            |
| Jean Asselborn       | −0,6   | −0,9  | hoch      |            |
| Johann Wadephul      | +0,6   | +0,7  | hoch      |            |
| Judith Scheytt       | −1,8   | −1,6  | mittel    |            |
| Julian Reichelt      | +1,6   | +2,0  | hoch      |            |
| Kai Ambos            | −0,4   | −1,1  | hoch      |            |
| Kai Diekmann         | +1,2   | +1,6  | hoch      |            |
| Karim El-Gawhary     | −1,0   | −1,2  | hoch      |            |
| Kaya Yanar           | −0,8   | −1,2  | mittel    |            |
| Luisa Neubauer       | −0,3   | −0,7  | mittel    |            |
| Mathias Döpfner      | +1,8   | +1,8  | hoch      |            |
| Maxim Biller         | +0,2   | +1,3  | mittel    | ja         |
| Michael Lüders       | −1,0   | −1,8  | hoch      |            |
| Michael Wolffsohn    | +1,2   | +1,6  | hoch      |            |
| Michal Halev         | −0,8   | −0,4  | niedrig   |            |
| Mohammad Abuajwa     | −0,8   | −0,5  | niedrig   |            |
| Nadia Zaboura        | −0,8   | −0,7  | niedrig   |            |
| Natalie Amiri        | 0,0    | −0,4  | mittel    |            |
| Nicholas Potter      | +0,8   | +0,8  | mittel    |            |
| Nick Maynard         | −1,2   | −1,6  | hoch      |            |
| Nina Maleika         | −1,5   | offen | —         |            |
| Noam Petri           | +1,2   | +1,3  | mittel    |            |
| Noy Katsman          | −1,3   | −1,2  | mittel    |            |
| Oliver Pocher        | +0,6   | +0,8  | niedrig   |            |
| Omer Bartov          | −1,5   | −1,5  | hoch      |            |
| Philipp Peyman Engel | +1,3   | +1,7  | hoch      |            |
| Reza Pahlavi         | +1,5   | +1,7  | hoch      |            |
| Ronen Steinke        | +0,3   | −0,2  | niedrig   |            |
| Sari Nusseibeh       | −0,5   | −0,5  | mittel    |            |
| Stephan Detjen       | −0,4   | −1,0  | mittel    |            |
| Tankred Stöbe        | −0,8   | −0,3  | niedrig   |            |
| Tarek Baé            | −1,8   | −2,0  | hoch      |            |
| Tobias Huch          | +1,8   | +1,7  | hoch      |            |
| Tucker Carlson       | −0,8   | −1,7  | hoch      | ja         |
| Ulf Poschardt        | +1,5   | +1,7  | mittel    |            |
| Ussama Makdisi       | −1,2   | −2,0  | hoch      |            |
| Xavier Abu Eid       | −1,2   | −1,6  | hoch      |            |
| Yisrael Medad        | +2,0   | +2,0  | hoch      |            |
| Yonatan Zeigen       | −1,2   | −1,0  | hoch      |            |
| Yuli Novak           | −1,5   | −1,9  | hoch      |            |
