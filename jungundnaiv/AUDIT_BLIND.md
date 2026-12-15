# Audit & Qualitätsabgleich der Gästebewertungen: `Jung & Naiv` (Tilo Jung, 2025/2026)

**Datum:** 15. Dezember 2026  
**Umfang:** Alle **143** Gäste aus **157** Folgen von *Jung & Naiv* (2025/2026, `185` Auftritte): **124** neu recherchierte Gäste (`batch_01`–`batch_12`) sowie **19** Überschneidungsgäste, die bereits in den Blind-Audits von *RONZHEIMER.* (`14`) bzw. `{ungeskriptet}` (`5`) geprüft wurden.  
**Endstand nach Audit:** **115** Gäste mit mindestens einer belegten Achse (**53** auf allen drei Achsen: `lr` 65, `ki` 81, `la` 106), **28** `n.e.`, **362** belegte Einzelpositionen (`stances`, davon `264` mit Achsenbezug), **0** abgelaufene Redirect-Links, **0** defekte 404-Links.

---

## 1. Systematische Befunde bei der Prüfung der Vorarbeiten

1. **Wiederherstellung verworfener Recherchedaten (`batch_01`–`batch_08` vs. `guests_all.jsonl`):**
   - In der vorläufig zusammengeführten `guests_all.jsonl` waren 344 `vertexaisearch.cloud.google.com`-Weiterleitungslinks aus `batch_01_out.jsonl`–`batch_08_out.jsonl` ersatzlos entfernt statt per HTTP aufgelöst worden; infolgedessen waren über 60 bereits recherchierte Gäste (u. a. Ai Weiwei, Albrecht von Lucke, Alexander Schweitzer, Anna Aeikens, Birgit Mahnkopf, Claudia Roth, Constanze Kurz, Dan Savage, Dennis Radtke, Elif Eralp, Eva von Redecker, Gabriel Zucman, Isabella Weber, Kimberlé Crenshaw, Klaus Dörre, Lea Ypi, Maral Koohestanian) auf `null` / `0 Stances` zurückgesetzt worden.
   - **Behebung:** Alle 341 funktionsfähigen Redirect-Links aus `batch_01`–`batch_08` wurden automatisiert per HTTP-Request in ihre kanonischen Original-URLs aufgelöst und alle Bewertungen samt 211 Stances vollständig wiederhergestellt.
2. **Bereinigung von 14 defekten / 404-Direktlinks in `batch_09`–`batch_12`:**
   - Ein vollständiger HTTP-Check über alle 492 URLs deckte in `batch_09`–`batch_12` 14 nicht erreichbare bzw. veraltete Direktlinks auf (u. a. ein falscher Verlagslink `c-h-beck.de` statt Kiepenheuer & Witsch `kiwi-verlag.de` bei Ulrike Herrmann sowie veraltete Ministeriums-/Parteipfade bei Olaf Scholz, Steffi Lemke, Peter Tschentscher, Steffen Krach und Werner Graf). Sämtliche defekten Links wurden durch live geprüfte (`HTTP 200`) kanonische Quellen ersetzt.
3. **Rücknahme unbelegter Nebenachsen-Schätzungen in `batch_09`–`batch_12`:**
   - Wo der eigene Belegtext ausdrücklich festhielt, dass kein Wirtschafts- oder Parteiprogramm vorliegt (z. B. `lr -0.2 / ki -0.1` bei Wolfgang Benz, `ki -0.6` bei Noy Katsman, `ki -0.4` bei Yuli Novak), wurden die spekulativen Nebenachsen gemäß Runde-3-Methodik (`0.0 ≠ NONE`) konsequent auf `null` gesetzt.
4. **Versehentliche Änderungen an `research/r2/batch_01_r2.jsonl` und `batch_02_r2.jsonl`:**
   - Zwei Ronzheimer-R2-Dateien waren durch einen früheren Lauf mit älteren Entwurfsständen überschrieben worden und wurden verlustfrei aus `HEAD` wiederhergestellt (`check_round.py r2` bestätigt wieder alle `718` Stances).

---

## 2. Inhaltliche Einzelkorrekturen & Kalibrierungsabgleich (17 Gäste)

| Gast | Vorher (`lr / ki / la`, Konf.) | **Nach Audit** | Begründung des Abgleichs |
| --- | --- | --- | --- |
| **Werner Graf** | `−0.5 / −0.4 / −0.9` (`hoch`) | **`−1.1 / −1.2 / −1.2` (`hoch`)** | Deutlich unterkalibriert: Graf führt den linken Berliner Grünen-Flügel und trat als Spitzenkandidat 2026 offensiv für die Vergesellschaftung großer Wohnungskonzerne (*Deutsche Wohnen & Co. enteignen*) ein. |
| **Yonatan Zeigen** | `−0.6 / −0.3 / −1.0` (`niedrig`) | **`−1.1 / −0.9 / −1.3` (`mittel`)** | Kandidiert für die aus *Standing Together* hervorgegangene neue jüdisch-arabische linke Partei *„A Place For Us All“ (Makom Lekulanu)* (Thema von Folge `#837`); mit direkten Parteiquellen hinterlegt. |
| **Yuli Novak** | `−0.9 / −0.4 / −1.2` (`hoch`) | **`−1.2 / null / −1.4` (`hoch`)** | Amtsantritt als B'Tselem-Geschäftsführerin auf **2023** (statt 2022) korrigiert; unbelegtes `ki` auf `null`; `lr`/`la` mit Dror Etkes (`−1.2 / null / −1.4`) harmonisiert. |
| **Steffen Krach** | `−0.6 / −0.5 / −0.2` (`mittel`) | **`−0.7 / −0.6 / −0.3` (`hoch`)** | Als gewählter Regionspräsident und Berliner SPD-Spitzenkandidat 2026 auf `hoch` gesetzt; verifizierte Wahlkampfquellen 2025/2026 ergänzt. |
| **Nora Seitz** | `+1.0 / +0.7 / +0.4` (`mittel`) | **`+1.0 / +0.8 / +0.7` (`hoch`)** | Als CDU-Bundestagsabgeordnete mit klaren Ausschusspositionen (gegen Mindestlohnpolitik, für niedrigere Sozialabgaben und restriktive GEAS-/Asylordnung) analog zu Anna Aeikens auf `hoch` kalibriert. |
| **Tom Krebs** | `−0.6 / −0.7 / −0.4` (`mittel`) | **`−0.7 / −0.9 / null` (`mittel`)** | Mitglied im wirtschaftspolitischen Beirat der SPD und Autor von Hans-Böckler-/IMK-Studien zu Mindestlohn und Goldener Investitionsregel; unbelegtes `la` auf `null`. |
| **Quinn Slobodian** | `−0.8 / −0.8 / −0.8` (`mittel`) | **`null / −0.9 / −0.9` (`mittel`)** | Parteiloser kanadischer Historiker in den USA: `lr` analog zu Isabella Weber und Miriam Rehm auf `null`, Kapitalismus- und Rechtslibertarismuskritik auf `ki`/`la` geschärft. |
| **Sven Beckert** | `−0.6 / −0.9 / −0.6` (`niedrig`) | **`null / −0.9 / null` (`niedrig`)** | Öffentliche normative Aussagen beschränken sich auf staatliche Marktregulierung und Ungleichheit (`ki −0.9`); `lr` und `la` auf `null`. |
| **Wolfgang Benz** | `−0.2 / −0.1 / −0.9` (`mittel`) | **`null / null / −0.9` (`mittel`)** | Keine Partei- oder Wirtschaftsprogrammatik (`lr`/`ki` auf `null`); klar antifaschistisch-demokratisches Profil (`la −0.9`), Tagesspiegel-Quelle ergänzt. |
| **Thomas Schüller** | `−0.3 / −0.2 / −0.8` (`mittel`) | **`null / null / −0.8` (`mittel`)** | Reformkatholisches, staatskirchen- und grundrechtsliberales Profil betrifft `la`; unbelegte Nebenachsen `lr`/`ki` auf `null`. |
| **Noy Katsman** | `−1.1 / −0.6 / −1.3` (`mittel`) | **`−1.1 / null / −1.3` (`mittel`)** | Indirekt geschätzter `ki`-Wert ohne wirtschaftspolitisches Programm auf `null` bereinigt. |
| **Sari Nusseibeh** | `−0.3 / −0.2 / −0.7` (`mittel`) | **`null / null / −0.9` (`mittel`)** | Säkular-liberaler Philosoph und Mitgründer von *The People's Voice* (gleiche Bürgerrechte, Gewaltfreiheit → `la −0.9`); keine Wirtschafts-/Parteiprogrammatik (`lr`/`ki` `null`). |
| **Ussama Makdisi** | `−0.8 / −0.5 / −0.9` (`mittel`) | **`null / null / −0.9` (`mittel`)** | Historiker des säkularen Pluralismus (*Age of Coexistence*); `lr` und `ki` mangels innen-/wirtschaftspolitischer Programmatik auf `null`. |
| **Xavier Abu Eid** | `−0.4 / −0.3 / −0.6` (`niedrig`) | **`null / null / −0.6` (`niedrig`)** | Völkerrechts- und Diplomatieprofil ohne Wirtschaftsagenda (`lr`/`ki` auf `null`). |
| **Yisrael Medad** | `+1.4 / +0.4 / +1.1` (`mittel`) | **`+1.4 / null / +1.2` (`mittel`)** | Revisionistisch-zionistischer Siedleraktivist (Shiloh, *Jerusalem Post*); unbelegtes `ki` auf `null`, Primärquellen ergänzt. |
| **Tankred Stöbe** | `null / −0.4 / −0.7` (`niedrig`) | **`null / null / null` (`n.e.`)** | Methodische Harmonisierung mit Mitdiskutant Nick Maynard (gleiches Oxford-Panel): humanitäre Notfallmedizin in Kriegsgebieten als Stances (`axis: null`) ohne innenpolitische Achsenverortung. |
| **Sebastian Huhnholz** | `null / null / −0.4` (`niedrig`) | **`null / null / null` (`n.e.`)** | Analytischer Ideenhistoriker ohne eigenes politisches Forderungsprogramm (konsistent mit Philip Manow und Stefan Kühl); Philip Manow zugleich um 2 belegte Stances (*Unter Beobachtung*, Kritik am AfD-Verbot) ergänzt. |
