# Blind-Prüfung der Kernachsen durch ein anderes Modell (Dezember 2026)

**Stand: vorbereitet, Ergebnisse stehen aus.**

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
