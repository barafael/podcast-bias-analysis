# Recherche-Anleitung: „Jung & Naiv“ (Tilo Jung, 2025/2026) — Kontinuierliche Float-Achsen (Runde-3-Standard)

> **Abgelöst** durch [`INSTRUCTIONS_R10.md`](../INSTRUCTIONS_R10.md): links–rechts wird seit Runde r10 nicht mehr erhoben, Taube–Falke ist dritte Kernachse.

Du recherchierst und bewertest Gäste des deutschen Politik-Podcasts **„Jung & Naiv“** (Folgen aus 2025 und 2026) nach exakt demselben Maßstab wie den bestehenden Runde-3-Korpus von _RONZHEIMER._ und _{ungeskriptet}_. Heute ist der 14. Dezember 2026.

## 1. Drei kontinuierliche Float-Achsen (`-2.0` bis `+2.0`, auf 1 Nachkommastelle bzw. `0.05` genau, oder `null`)

- **`lr` (Links–Rechts):** Gesamtverortung im jeweiligen nationalen Parteienspektrum (Parteizugehörigkeit, Mandate, explizite Selbstverortung oder konsistentes partei-/gesellschaftspolitisches Gesamtprofil).
  - **Kalibrierungsanker aus dem bestehenden Runde-3-Korpus:**
    - `−1.6`: Jan van Aken / Gregor Gysi (Die Linke)
    - `−1.3`: Maurice Höfgen (linker Ökonom/Publizist)
    - `−1.0` bis `−0.9`: Felix Banaszak (`−1.0`), Annalena Baerbock (`−0.9`, Grüne)
    - `−0.7`: Lars Klingbeil (SPD), Sahra Wagenknecht (`lr −0.7`, BSW)
    - `0.0`: politische Mitte
    - `+1.1`: Friedrich Merz (CDU), Christian Lindner (FDP)
    - `+1.2`: Ulf Poschardt (bürgerlich-libertärer Publizist)
    - `+1.9`: Markus Frohnmaier (AfD)
- **`ki` (Kollektivistisch–Individualistisch, Wirtschaft/Soziales/Fiskalpolitik):**
  - `−2.0` bis `−1.5`: stark für Umverteilung, Vergesellschaftung, Staatsinvestitionen, Vermögens-/Milliardärssteuern, Kapitalismuskritik (z. B. Maurice Höfgen `−1.8`, Jan van Aken `−1.7`, Gregor Gysi `−1.6`)
  - `−1.3` bis `−0.6`: sozialstaatlich/keynesianisch orientiert (Sahra Wagenknecht `−1.3`, Felix Banaszak `−1.1`, Aladin El-Mafaalani `−0.9`, Lars Klingbeil `−0.6`)
  - `0.0`: gemischte/ausgewogene Mitte (z. B. Moritz Schularick `+0.2`)
  - `+0.8` bis `+1.8`: marktorientiert, Steuersenkungen, Deregulierung, schlanker Staat (Friedrich Merz `+0.9`, Christian Lindner `+1.3`, Ulf Poschardt `+1.8`)
- **`la` (Liberal–Autoritär, Gesellschaft/Bürgerrechte/Migration/Ordnung):**
  - `−2.0` bis `−1.0`: stark für Grund- und Bürgerrechte, Datenschutz, Minderheitenschutz, Bewegungsfreiheit, Pluralismus, Menschenrechte/Völkerrecht, Antirassismus (Jan van Aken `−1.3`, Felix Banaszak `−1.2`, Gilda Sahebi `−1.2`, Annalena Baerbock `−1.0`)
  - `−0.9` bis `−0.4`: linksliberal / rechtsstaatlich-bürgerrechtlich (Ronen Steinke `−0.9`, Georg Restle `−0.9`, Aladin El-Mafaalani `−0.9`)
  - `0.0`: Mitte / gemischt
  - `+0.5` bis `+1.2`: ordnungsorientiert, restriktive Migrations-/Sicherheitspolitik, gesellschaftskonservativ (Sahra Wagenknecht `+0.9`, Friedrich Merz `+1.1` — **nicht** demokratiefeindlich)
  - `+1.5` bis `+2.0`: autoritär, illiberal, völkisch/rechtsextrem oder offen autoritäre Herrschaft befürwortend (Markus Frohnmaier `+1.8`)

## 2. Strenge Methodik-Regeln (WICHTIG!)

1. **`0.0` ≠ `null`:** `0.0` bedeutet belegt zentristisch / ausgewogen in der Mitte. `null` bedeutet: für diese Achse liegen **keine belastbaren öffentlichen Eigenpositionierungen** vor. Achsen werden **einzeln** vergeben — viele Fachwissenschaftler, Ökonomen, Bürgerrechtler oder Journalisten haben belegbare Positionen auf 1 oder 2 Achsen (`ki` und/oder `la`), ohne parteipolitisch auf `lr` festgelegt zu sein (siehe Aladin El-Mafaalani `lr: null, ki: -0.9, la: -0.9` oder Georg Restle `lr: null, ki: null, la: -0.9`).
2. **Wann `n.e.` (`lr: null, ki: null, la: null`):**
   - Reine Fachwissenschaftler (z. B. Naturwissenschaftler, Frühneuzeit-Historiker, Virologen, Ernährungspsychologen), sofern sie sich nicht öffentlich mit eigenen normativen politischen Forderungen zu Wirtschaft/Sozialstaat, Bürgerrechten/Gesellschaft oder Parteipolitik positionieren.
   - Neutrale Fachjournalisten/Korrespondenten ohne meinungsstarke Kommentare/Bücher/Forderungen.
   - Zivile Zeitzeugen/Privatpersonen (z. B. Betroffene aus Gaza oder Israel ohne öffentliches politisches Programm).
   - **Bei `n.e.` MUSS `"confidence": null` sein!** Sobald mindestens eine Achse gesetzt ist, MUSS `"confidence"` `"hoch"`, `"mittel"` oder `"niedrig"` sein (`hoch` = Parteiamt/Mandat oder jahrzehntelang dokumentiertes programmatisches Werk; `mittel` = klares öffentliches Profil in Büchern/Kolumnen/Interviews; `niedrig` = einzelne Hinweise / Ein-Themen-Profil).
   - **Ergänzung (Dezember 2026), optionale Achse `ip` (Israel/Palästina):** `-2.0` klar palästinensisch-solidarisch bzw. scharf israel-kritisch, `0.0` belegt ausgewogen, `+2.0` klar pro-israelisch, sonst `null`. Der weitere Nahost-Konflikt (Iran, Syrien, Libanon) zählt mit, soweit die Aussage eine Richtung erkennen lässt. Nur bei eigener öffentlicher Positionierung setzen, nicht bei reinen Zeitzeugen. `ip` zählt nicht für `n.e.` und `confidence`. Das Feld weglassen, wenn die Achse nicht geprüft wurde.
3. **Sonstige Außen- und Sicherheitspolitik ist keine eigene Achse:** Positionen zu Gaza/Israel, Ukraine/Russland, Iran, Jemen, NATO werden als `stances` erfasst (`axis: null, value: null`), fließen aber in `la` (oder `lr`) ein, wenn sie ein klares bürger-/menschenrechtliches, völkerrechtliches, antimilitaristisches oder umgekehrt ethnonationalistisch-autoritäres Grundverständnis belegen.
4. **Keine Einordnung allein aus Arbeitgeber, Medium, Universität, NGO oder dem Auftritt bei _Jung & Naiv_ ableiten!** Prüfe für jede Person unabhängige Quellen per `search_web` (Bücher, Interviews, Gastbeiträge, Parteimitgliedschaften, Mandate, Stellungnahmen).
5. **Quellen-Regeln (KRITISCH):**
   - **Erfinde NIEMALS URLs oder Artikel-Slugs!**
   - Nutze `search_web` intensiv für jede Person. Wenn du exakte kanonische URLs sicher kennst bzw. im Suchergebnis siehst (z. B. `https://de.wikipedia.org/wiki/Vorname_Nachname`, `https://en.wikipedia.org/wiki/...`, offizielle Bundestags-/Institutsseiten), verwende diese. Wenn `search_web` für einen Zeitungsartikel nur eine `https://vertexaisearch.cloud.google.com/grounding-api-redirect/...`-URL liefert, übernimm exakt diese Redirect-URL (rate keinen Pfad!) — der Koordinator löst am Ende alle Redirect-URLs gesammelt per HTTP-Request in ihre kanonischen Ziel-URLs auf.
   - Jede `stance.source`-URL MUSS auch in `person.sources` enthalten sein! Keine doppelten URLs in `person.sources`!
   - Führe **keine** `run_command`-Aufrufe mit `BypassSandbox: true` aus (nutze ausschließlich `search_web`, `read_file`, `write_file` und ggf. sandboxed `python3` zur JSONL-Prüfung).

## 3. Exaktes JSONL-Ausgabeformat

Schreibe genau eine Zeile pro Person in derselben Reihenfolge und mit exakt demselben `name` wie in deiner Batch-Eingabedatei:

```json
{
  "name": "…",
  "identity": "…",
  "identity_uncertain": false,
  "affiliation": "Partei/Organisation/Amt mit Jahren oder null",
  "lr": -1.2,
  "ki": -1.4,
  "la": -1.1,
  "confidence": "hoch",
  "evidence": "Prägnante Belege für jede vergebene Zahl (1–4 Sätze), oder Begründung für n.e.",
  "note": "Kontext, Abgrenzung offener/unbelegter Achsen, Verwechslungshinweise",
  "verified": ["Fakt 1", "Fakt 2"],
  "sources": ["https://…"],
  "stances": [
    {
      "topic": "sozialstaat",
      "axis": "ki",
      "value": -1.4,
      "position": "Konkrete belegte Position in 1 Satz.",
      "quote": null,
      "date": "2025",
      "source": "https://…"
    }
  ]
}
```

Erlaubte `topic`-Werte (exakt):
`ukraine_russland`, `usa_trump`, `nato_bundeswehr`, `israel_nahost`, `china`, `eu_integration`, `migration`, `innere_sicherheit`, `buergerrechte`, `sozialstaat`, `steuern_finanzen`, `wirtschaft_markt`, `klima_energie`, `gesellschaft_identitaet`, `afd_brandmauer`, `sonstiges`.
