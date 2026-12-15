//! Example queries for the notebook and native check (`rzcheck`): each query runs as
//! guest against the sealed corpus.

pub const GALLERY: &[(&str, &str)] = &[
    (
        "Wie viele Gäste sind auf allen drei Achsen eingeordnet?",
        "SELECT count() AS n FROM person\nWHERE lr IS NOT NONE AND la IS NOT NONE AND ki IS NOT NONE\nGROUP ALL;",
    ),
    (
        "Die Verteilung der Links-Rechts-Achse (gerundet)",
        "SELECT math::round(lr) AS lr_band, count() AS gaeste\nFROM person\nWHERE lr IS NOT NONE\nGROUP BY lr_band\nORDER BY lr_band;",
    ),
    (
        "Wer steht am rechten Rand (lr ≥ 1.5)?",
        "SELECT name, lr, la, ki, confidence\nFROM person\nWHERE lr >= 1.5\nORDER BY lr DESC, name;",
    ),
    (
        "Vollständig eingeordnete Gäste, nach Autoritarismus",
        "SELECT name, lr, la, ki, confidence\nFROM person\nWHERE lr IS NOT NONE AND la IS NOT NONE AND ki IS NOT NONE\nORDER BY la DESC, lr DESC;",
    ),
    (
        "Hohe Konfidenz: die sichersten Einordnungen",
        "SELECT name, lr, la, ki\nFROM person\nWHERE confidence = \"hoch\"\nORDER BY la DESC;",
    ),
    (
        "Die häufigsten Gäste",
        "SELECT in.name AS gast, count() AS auftritte\nFROM appeared_in\nGROUP BY gast\nORDER BY auftritte DESC\nLIMIT 10;",
    ),
    (
        "Folgen des Jahres 2026",
        "SELECT date, title\nFROM episode\nWHERE date >= d\"2026-01-01\"\nORDER BY date DESC\nLIMIT 20;",
    ),
    (
        "Wer sprach in Folgen mit „Trump“ im Titel?",
        "SELECT out.title AS folge, in.name AS gast\nFROM appeared_in\nWHERE out.title CONTAINS \"Trump\"\nORDER BY folge\nLIMIT 20;",
    ),
    (
        "Gäste mit AfD-Bezug in Rolle oder Umfeld",
        "SELECT name, identity, affiliation\nFROM person\nWHERE identity CONTAINS \"AfD\" OR affiliation CONTAINS \"AfD\";",
    ),
    (
        "Ukraine in den Folgenbeschreibungen",
        "SELECT date, title\nFROM episode\nWHERE description CONTAINS \"Ukraine\"\nORDER BY date DESC\nLIMIT 10;",
    ),
    (
        "Aktuelle Bewertungen (Runde 3) als Tabelle",
        "SELECT person.name AS name, lr, la, ki, status, confidence\nFROM assessment\nWHERE round = \"web_r3\"\nORDER BY name\nLIMIT 50;",
    ),
    (
        "Wie viele Quellen stecken in der aktuellen Runde?",
        "SELECT count() AS bewertungen, math::sum(array::len(sources)) AS quellen\nFROM assessment\nWHERE round = \"web_r3\"\nGROUP ALL;",
    ),
    (
        "Belege und Quellen einer Person",
        "SELECT person.name AS gast, evidence, note, sources\nFROM assessment\nWHERE person.name = \"Michel Abdollahi\";",
    ),
    (
        "Welche Achsen-Kombinationen kommen vor?",
        "SELECT lr, la, ki, count() AS n\nFROM person\nGROUP BY lr, la, ki\nORDER BY n DESC\nLIMIT 15;",
    ),
    (
        "Welche Themen haben die meisten belegten Positionen?",
        "SELECT topic, count() AS n\nFROM stance\nWHERE round = \"web_r3\"\nGROUP BY topic\nORDER BY n DESC;",
    ),
    (
        "Belegte Positionen zu Ukraine und Russland",
        "SELECT person.name AS gast, position, date, source\nFROM stance\nWHERE round = \"web_r3\" AND topic = \"ukraine_russland\"\nORDER BY date DESC\nLIMIT 20;",
    ),
    (
        "Gäste in beiden Podcasts (Ronzheimer & {ungeskriptet})",
        "SELECT name, lr, la, ki, confidence\nFROM person\nWHERE count(->appeared_in->episode[WHERE podcast = \"ronzheimer\"]) > 0\n  AND count(->appeared_in->episode[WHERE podcast = \"ungeskriptet\"]) > 0\nORDER BY name;",
    ),
    (
        "Gäste bei Jung & Naiv (mit Achsen)",
        "SELECT name, lr, la, ki, confidence, affiliation\nFROM person\nWHERE count(->appeared_in->episode[WHERE podcast = \"jungundnaiv\"]) > 0 AND lr != NONE\nORDER BY lr DESC, name;",
    ),
    (
        "Folgen pro Podcast im Korpus",
        "SELECT podcast, count() AS folgen\nFROM episode\nGROUP BY podcast;",
    ),
    (
        "Achsen-Mittelwerte je Podcast",
        "RETURN {\n  ronzheimer: (SELECT count() AS gaeste, math::mean(lr) AS lr_mean, math::mean(la) AS la_mean, math::mean(ki) AS ki_mean FROM person WHERE lr != NONE AND la != NONE AND ki != NONE AND count(->appeared_in->episode[WHERE podcast = \"ronzheimer\"]) > 0 GROUP ALL)[0],\n  ungeskriptet: (SELECT count() AS gaeste, math::mean(lr) AS lr_mean, math::mean(la) AS la_mean, math::mean(ki) AS ki_mean FROM person WHERE lr != NONE AND la != NONE AND ki != NONE AND count(->appeared_in->episode[WHERE podcast = \"ungeskriptet\"]) > 0 GROUP ALL)[0],\n  jungundnaiv: (SELECT count() AS gaeste, math::mean(lr) AS lr_mean, math::mean(la) AS la_mean, math::mean(ki) AS ki_mean FROM person WHERE lr != NONE AND la != NONE AND ki != NONE AND count(->appeared_in->episode[WHERE podcast = \"jungundnaiv\"]) > 0 GROUP ALL)[0]\n};",
    ),
];
