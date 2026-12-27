-- Einmalige Anpassung einer bestehenden Datenbank an das Schema mit hd (die Definitionen im Schema stehen
-- mit IF NOT EXISTS und ändern bestehende Felder nicht). Ausführen mit:
--   python3 db.py [--db NAME] query "$(cat archive/hd_axis/migrate_schema.surql)"
DEFINE FIELD OVERWRITE lr ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Nur bis Runde r9';
DEFINE FIELD OVERWRITE hd ON standing TYPE option<float> ASSERT $value = NONE OR ($value >= -2.0 AND $value <= 2.0)
  COMMENT 'Kernachse seit Runde r10: Taube (-2) … Falke (+2)';
DEFINE FIELD OVERWRITE status ON standing COMPUTED
  IF ki != NONE AND la != NONE { 'eingeordnet' }
  ELSE IF ki != NONE OR la != NONE { 'teilweise' }
  ELSE { 'n.e.' };
DEFINE FIELD OVERWRITE axis ON stance TYPE option<string> ASSERT $value = NONE OR $value IN ['lr', 'ki', 'la', 'hd', 'ip', 'ur'];
DEFINE FIELD OVERWRITE item ON stance TYPE option<string>
  ASSERT $value = NONE OR $value IN ['spending', 'service', 'arms', 'deterrence', 'deployment']
  COMMENT 'Frage der Achse hd, nur bei axis = hd';
DEFINE FIELD OVERWRITE axis ON audit TYPE string ASSERT $value IN ['lr', 'ki', 'la', 'hd', 'ip', 'ur'];
