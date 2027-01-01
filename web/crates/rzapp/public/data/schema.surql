-- Schema der Podcast-Gästekarte (SurrealDB 3.x). Im Mittelpunkt stehen Personen; alles andere hängt an ihnen:
--
--   person -appeared_in-> episode, episode.podcast -> podcast
--   person -hosts-> podcast
--   person -wrote-> publication
--   standing.person -> person          eine Einordnung je Person und Runde (Historie bleibt erhalten)
--   stance.person, stance.standing     eine belegte Einzelposition aus dieser Einordnung
--   round (record::id = standing.round) eine Runde mit Ziel und Methode
--   decision.round, decision.person    warum eine Änderung einer Runde übernommen wurde
--
-- Drei Kernachsen und zwei optionale, jeweils -2.0 … +2.0 (NONE = nicht belegbar)
--   ki  kollektivistisch (-2) … individualistisch (+2)          (Wirtschaft/Soziales)
--   la  liberal (-2) … autoritär/ordnungsorientiert (+2)         (Gesellschaft)
--   hd  Taube (-2) … Falke (+2): Haltung zu militärischer Gewalt und Abschreckung, berechnet als Mittel
--       aus fünf Fragen (stance.item: spending, service, arms, deterrence, deployment), mind. zwei belegt
--   ip  Israel/Palästina und Nahost-Konflikt, optional und meist NONE: klar palästinensisch-solidarisch
--       bzw. scharf israel-kritisch (-2) … klar pro-israelisch (+2), 0 = ausgewogen
--   ur  Ukraine/Russland (Russlands Krieg gegen die Ukraine), optional und meist NONE: klar russlandnah (-2)
--       … klar pro-ukrainisch (+2), 0 = ausgewogen
-- Konfidenz bezieht sich nur auf die Kernachsen, der Status vorerst nur auf ki und la (hd zählt noch nicht mit).
-- lr  links (-2) … rechts (+2): bis Runde r9 erhoben, seitdem nicht mehr (fast vollständig aus ki und la
--     zusammengesetzt, siehe archive/hd_axis/); bleibt in älteren Einordnungen als Verlauf erhalten.
--
-- Die aktuelle Einordnung steht bewusst nicht an der Person: fn::current_standing(person) findet sie.

DEFINE TABLE IF NOT EXISTS person SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine Person: Gast, Host oder beides';
DEFINE FIELD IF NOT EXISTS name               ON person TYPE string;
DEFINE FIELD IF NOT EXISTS aliases            ON person TYPE array<string> DEFAULT [];
DEFINE FIELD IF NOT EXISTS identity           ON person TYPE option<string>;
DEFINE FIELD IF NOT EXISTS identity_uncertain ON person TYPE bool DEFAULT false;
DEFINE FIELD IF NOT EXISTS affiliation        ON person TYPE option<string>;
DEFINE INDEX IF NOT EXISTS person_name ON person FIELDS name UNIQUE;

DEFINE TABLE IF NOT EXISTS podcast SCHEMAFULL
  PERMISSIONS FOR select FULL;
DEFINE FIELD IF NOT EXISTS name        ON podcast TYPE string;
DEFINE FIELD IF NOT EXISTS description ON podcast TYPE option<string>;
DEFINE FIELD IF NOT EXISTS feed_url    ON podcast TYPE option<string>
  COMMENT 'Der Feed, aus dem podcast fetch liest';
DEFINE FIELD IF NOT EXISTS feeds       ON podcast TYPE array<object> DEFAULT []
  COMMENT 'Woher die Feeds stammen: url, found_via (wie gefunden), checked_at (letzter Abruf, YYYY-MM-DD)';
DEFINE FIELD IF NOT EXISTS feeds[*].url        ON podcast TYPE string;
DEFINE FIELD IF NOT EXISTS feeds[*].found_via  ON podcast TYPE string;
DEFINE FIELD IF NOT EXISTS feeds[*].checked_at ON podcast TYPE option<string>;
DEFINE FIELD IF NOT EXISTS position    ON podcast TYPE int
  COMMENT 'Reihenfolge der Tabs';

DEFINE TABLE IF NOT EXISTS episode SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine Folge aus dem offiziellen RSS-Feed';
DEFINE FIELD IF NOT EXISTS guid        ON episode TYPE string;
DEFINE FIELD IF NOT EXISTS podcast     ON episode TYPE record<podcast>;
DEFINE FIELD IF NOT EXISTS date        ON episode TYPE datetime;
DEFINE FIELD IF NOT EXISTS title       ON episode TYPE string;
DEFINE FIELD IF NOT EXISTS url         ON episode TYPE option<string>;
DEFINE FIELD IF NOT EXISTS description ON episode TYPE option<string>;
DEFINE INDEX IF NOT EXISTS episode_guid ON episode FIELDS guid UNIQUE;
DEFINE INDEX IF NOT EXISTS episode_podcast ON episode FIELDS podcast;

DEFINE TABLE IF NOT EXISTS publication SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Ein Werk: Buch, Artikel, Film …';
DEFINE FIELD IF NOT EXISTS title        ON publication TYPE string;
DEFINE FIELD IF NOT EXISTS kind         ON publication TYPE string
  ASSERT $value IN ['buch', 'artikel', 'film', 'sonstiges'];
DEFINE FIELD IF NOT EXISTS year         ON publication TYPE option<int>;
DEFINE FIELD IF NOT EXISTS publisher    ON publication TYPE option<string>;
DEFINE FIELD IF NOT EXISTS url          ON publication TYPE option<string>;

DEFINE TABLE IF NOT EXISTS appeared_in TYPE RELATION IN person OUT episode SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'person -> appeared_in -> episode (als Gast)';
DEFINE INDEX IF NOT EXISTS appeared_unique ON appeared_in FIELDS in, out UNIQUE;

DEFINE TABLE IF NOT EXISTS hosts TYPE RELATION IN person OUT podcast SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'person -> hosts -> podcast';
DEFINE INDEX IF NOT EXISTS hosts_unique ON hosts FIELDS in, out UNIQUE;

DEFINE TABLE IF NOT EXISTS standing SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Die Einordnung einer Person in einer Recherche-Runde';
DEFINE FIELD IF NOT EXISTS person      ON standing TYPE record<person>;
DEFINE FIELD IF NOT EXISTS round       ON standing TYPE string
  COMMENT 'r1 = erste Web-Recherche (Außenpolitik nur als Kontext); ab r2 fließt Außenpolitik in die drei Achsen ein; ab r3 Float-Werte';
DEFINE FIELD IF NOT EXISTS assessed_at ON standing TYPE datetime;
DEFINE FIELD IF NOT EXISTS lr ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Nur bis Runde r9';
DEFINE FIELD IF NOT EXISTS ki ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0);
DEFINE FIELD IF NOT EXISTS la ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0);
DEFINE FIELD IF NOT EXISTS ip ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Optional; in den Runden r1 und r2 nicht erhoben';
DEFINE FIELD IF NOT EXISTS hd ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Kernachse seit Runde r10: Taube (-2) … Falke (+2)';
DEFINE FIELD IF NOT EXISTS ur ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Optional; Ukraine/Russland, nur an der jeweils aktuellen Einordnung gesetzt';
DEFINE FIELD IF NOT EXISTS status      ON standing COMPUTED
  IF ki != NONE AND la != NONE { 'eingeordnet' }
  ELSE IF ki != NONE OR la != NONE { 'teilweise' }
  ELSE { 'n.e.' };
DEFINE FIELD IF NOT EXISTS confidence  ON standing TYPE option<string>
  ASSERT $value = NONE OR $value IN ['hoch', 'mittel', 'niedrig'];
DEFINE FIELD IF NOT EXISTS evidence    ON standing TYPE option<string>;
DEFINE FIELD IF NOT EXISTS note        ON standing TYPE option<string>;
DEFINE FIELD IF NOT EXISTS verified    ON standing TYPE array<string> DEFAULT []
  COMMENT 'Bei der Recherche geprüfte Fakten';
DEFINE FIELD IF NOT EXISTS sources     ON standing TYPE array<string> DEFAULT [];
DEFINE INDEX IF NOT EXISTS standing_person_round ON standing FIELDS person, round UNIQUE;

DEFINE TABLE IF NOT EXISTS wrote TYPE RELATION IN person OUT publication SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'person -> wrote -> publication (mehrere Kanten bei gemeinsamen Werken)';
DEFINE FIELD IF NOT EXISTS mentioned_in ON wrote TYPE option<record<standing>>
  COMMENT 'Einordnung, deren Text das Werk nennt';
DEFINE INDEX IF NOT EXISTS wrote_unique ON wrote FIELDS in, out UNIQUE;

DEFINE TABLE IF NOT EXISTS stance SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine einzelne, belegte Position einer Person zu einem Thema';
DEFINE FIELD IF NOT EXISTS person   ON stance TYPE record<person>;
DEFINE FIELD IF NOT EXISTS standing ON stance TYPE record<standing>;
DEFINE FIELD IF NOT EXISTS topic    ON stance TYPE string
  ASSERT $value IN ['ukraine_russland', 'usa_trump', 'nato_bundeswehr', 'israel_nahost', 'china', 'eu_integration',
                    'migration', 'innere_sicherheit', 'buergerrechte', 'sozialstaat', 'steuern_finanzen',
                    'wirtschaft_markt', 'klima_energie', 'gesellschaft_identitaet', 'afd_brandmauer', 'sonstiges'];
DEFINE FIELD IF NOT EXISTS axis     ON stance TYPE option<string> ASSERT $value = NONE OR $value IN ['lr', 'ki', 'la', 'hd', 'ip', 'ur'];
DEFINE FIELD IF NOT EXISTS item     ON stance TYPE option<string>
  ASSERT $value = NONE OR $value IN ['spending', 'service', 'arms', 'deterrence', 'deployment']
  COMMENT 'Frage der Achse hd, nur bei axis = hd';
DEFINE FIELD IF NOT EXISTS value    ON stance TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0);
DEFINE FIELD IF NOT EXISTS position ON stance TYPE string;
DEFINE FIELD IF NOT EXISTS quote    ON stance TYPE option<string>;
DEFINE FIELD IF NOT EXISTS date     ON stance TYPE option<string>;
DEFINE FIELD IF NOT EXISTS source   ON stance TYPE option<string>;
DEFINE INDEX IF NOT EXISTS stance_person ON stance FIELDS person;
DEFINE INDEX IF NOT EXISTS stance_standing ON stance FIELDS standing;

DEFINE TABLE IF NOT EXISTS audit SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Blinde Gegenprüfung eines Achsenwerts durch eigene Webrecherche, mit allen Belegen';
DEFINE FIELD IF NOT EXISTS person     ON audit TYPE record<person>;
DEFINE FIELD IF NOT EXISTS axis       ON audit TYPE string ASSERT $value IN ['lr', 'ki', 'la', 'hd', 'ip', 'ur'];
DEFINE FIELD IF NOT EXISTS round      ON audit TYPE int COMMENT 'Laufende Nummer der Prüfung dieser Achse (1, 2, …)';
DEFINE FIELD IF NOT EXISTS audited_at ON audit TYPE datetime;
DEFINE FIELD IF NOT EXISTS previous   ON audit TYPE option<float>
  COMMENT 'Wert in der Datenbank zur Zeit der Prüfung; den Prüfenden nicht bekannt';
DEFINE FIELD IF NOT EXISTS value      ON audit TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Wert der Prüfung; NONE = keine ausreichende eigene Positionierung gefunden';
DEFINE FIELD IF NOT EXISTS confidence ON audit TYPE option<string> ASSERT $value = NONE OR $value IN ['hoch', 'mittel', 'niedrig'];
DEFINE FIELD IF NOT EXISTS reasoning  ON audit TYPE string;
DEFINE FIELD IF NOT EXISTS counter_evidence ON audit TYPE option<string>;
DEFINE FIELD IF NOT EXISTS outcome    ON audit TYPE string
  ASSERT $value IN ['übernommen', 'bestätigt', 'nicht übernommen', 'offen']
  COMMENT 'übernommen: als neue Runde eingetragen; bestätigt: höchstens 0,4 Abweichung; offen: noch nicht entschieden';
DEFINE FIELD IF NOT EXISTS evidence   ON audit TYPE array<object> DEFAULT [] COMMENT 'Die gefundenen Positionen mit Quelle';
DEFINE FIELD IF NOT EXISTS evidence[*].position    ON audit TYPE string;
DEFINE FIELD IF NOT EXISTS evidence[*].date        ON audit TYPE option<string>;
DEFINE FIELD IF NOT EXISTS evidence[*].source      ON audit TYPE string;
DEFINE FIELD IF NOT EXISTS evidence[*].page_opened ON audit TYPE bool COMMENT 'Seite selbst geöffnet, nicht nur Suchtreffer';
DEFINE FIELD IF NOT EXISTS evidence[*].direction   ON audit TYPE option<string> ASSERT $value = NONE OR $value IN ['+', '-', '0'];
DEFINE INDEX IF NOT EXISTS audit_person ON audit FIELDS person;
DEFINE INDEX IF NOT EXISTS audit_unique ON audit FIELDS person, axis, round UNIQUE;

DEFINE TABLE IF NOT EXISTS round SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine Runde: Recherche, Neueinordnung oder Textrunde. record::id(id) = standing.round';
DEFINE FIELD IF NOT EXISTS kind       ON round TYPE string ASSERT $value IN ['research', 'rescore', 'text', 'audit', 'import'];
DEFINE FIELD IF NOT EXISTS goal       ON round TYPE string COMMENT 'Wozu die Runde diente, in einem Satz';
DEFINE FIELD IF NOT EXISTS method     ON round TYPE option<string> COMMENT 'Verzeichnis mit Anleitung, Paketen, Ergebnissen und Entscheidungen';
DEFINE FIELD IF NOT EXISTS applied_at ON round TYPE datetime;
DEFINE FIELD IF NOT EXISTS people     ON round TYPE option<int> COMMENT 'Einordnungen, die die Runde geschrieben hat';

DEFINE TABLE IF NOT EXISTS decision SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Warum eine Änderung einer Runde übernommen, verworfen oder angepasst wurde';
DEFINE FIELD IF NOT EXISTS round        ON decision TYPE record<round>;
DEFINE FIELD IF NOT EXISTS person       ON decision TYPE record<person>;
DEFINE FIELD IF NOT EXISTS field        ON decision TYPE string COMMENT 'Feld der Einordnung, z. B. evidence oder la';
DEFINE FIELD IF NOT EXISTS action       ON decision TYPE string ASSERT $value IN ['accept', 'reject', 'edit'];
DEFINE FIELD IF NOT EXISTS by           ON decision TYPE string ASSERT $value IN ['rule', 'worker', 'agent', 'human']
  COMMENT 'rule = mechanische Regel, worker = Begründung des Bearbeiters, ohne Markierung übernommen, agent = Durchsicht durch einen Agenten, human = Durchsicht durch einen Menschen';
DEFINE FIELD IF NOT EXISTS reason       ON decision TYPE string;
DEFINE FIELD IF NOT EXISTS agent_reason ON decision TYPE option<string> COMMENT 'Begründung des Bearbeiters, wenn jemand anderes entschieden hat (by agent oder human)';
DEFINE FIELD IF NOT EXISTS flags        ON decision TYPE array<string> DEFAULT [] COMMENT 'Warum die Änderung durchgesehen werden musste';
DEFINE FIELD IF NOT EXISTS decided_at   ON decision TYPE datetime;
DEFINE INDEX IF NOT EXISTS decision_person ON decision FIELDS person;
DEFINE INDEX IF NOT EXISTS decision_round ON decision FIELDS round;

DEFINE FUNCTION IF NOT EXISTS fn::current_standing($person: record<person>) {
  RETURN (SELECT * FROM standing WHERE person = $person ORDER BY assessed_at DESC LIMIT 1)[0];
} COMMENT 'Die jüngste Einordnung einer Person, oder NONE (noch nicht recherchiert)' PERMISSIONS FULL;
