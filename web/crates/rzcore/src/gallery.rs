//! Example queries for the notebook and native check (`rzcheck`): each query runs as
//! guest against the sealed corpus.

pub const GALLERY: &[(&str, &str)] = &[
    (
        "Wie viele Personen sind auf allen drei Kernachsen eingeordnet?",
        "SELECT count() AS n\nFROM person\nWHERE fn::current_standing(id).status = \"eingeordnet\"\nGROUP ALL;",
    ),
    (
        "Wer steht am rechten Rand (lr ≥ 1.5)?",
        "SELECT name, s.lr AS lr, s.la AS la, s.ki AS ki, s.confidence AS confidence\nFROM (SELECT name, fn::current_standing(id) AS s FROM person)\nWHERE s.lr >= 1.5\nORDER BY lr DESC, name;",
    ),
    (
        "Verteilung der Links-Rechts-Achse (gerundet)",
        "SELECT math::round(s.lr) AS lr_band, count() AS personen\nFROM (SELECT fn::current_standing(id) AS s FROM person)\nWHERE s.lr != NONE\nGROUP BY lr_band\nORDER BY lr_band;",
    ),
    (
        "Vollständig eingeordnet, nach Autoritarismus",
        "SELECT name, s.lr AS lr, s.la AS la, s.ki AS ki, s.confidence AS confidence\nFROM (SELECT name, fn::current_standing(id) AS s FROM person)\nWHERE s.status = \"eingeordnet\"\nORDER BY la DESC, lr DESC;",
    ),
    (
        "Wer hat eine belegte Position zu Israel/Palästina?",
        "SELECT name, s.ip AS ip, s.lr AS lr, s.la AS la,\n  (SELECT VALUE position FROM stance WHERE standing = $parent.s.id AND topic = \"israel_nahost\") AS positionen\nFROM (SELECT name, fn::current_standing(id) AS s FROM person)\nWHERE s.ip != NONE\nORDER BY ip DESC, name;",
    ),
    (
        "Ukraine/Russland gegen Links–Rechts",
        "SELECT name, s.ur AS ur, s.lr AS lr, s.ip AS ip,\n  (SELECT VALUE position FROM stance WHERE standing = $parent.s.id AND topic = \"ukraine_russland\") AS positionen\nFROM (SELECT name, fn::current_standing(id) AS s FROM person)\nWHERE s.ur != NONE\nORDER BY ur, name;",
    ),
    (
        "Gegenprüfungen: wie weit lagen die Blind-Prüfungen daneben?",
        crate::queries::AGREEMENT,
    ),
    (
        "Gegenprüfungen: wo das Blind-Audit am stärksten abwich",
        "SELECT person.name AS name, axis, round AS pruefung, previous AS bisher, value AS audit, outcome,\n  math::abs(value - previous) AS abweichung, evidence.source AS quellen\nFROM audit\nWHERE value != NONE AND previous != NONE\nORDER BY abweichung DESC\nLIMIT 20;",
    ),
    (
        "Alles zu einer Person",
        "SELECT name, identity, affiliation,\n  fn::current_standing(id) AS einordnung,\n  ->wrote->publication.title AS werke,\n  ->hosts->podcast.name AS eigene_podcasts,\n  ->appeared_in->episode.title AS folgen\nFROM person:jana_hensel;",
    ),
    (
        "Wessen Einordnung hat sich zwischen den Runden am stärksten verschoben?",
        "SELECT person.name AS name, lr AS lr_r3, alt AS lr_r1, math::abs(lr - alt) AS verschiebung\nFROM (SELECT person, lr, type::record(\"standing\", string::concat(record::id(person), \"__r1\")).lr AS alt\n  FROM standing WHERE round = \"r3\")\nWHERE lr != NONE AND alt != NONE\nORDER BY verschiebung DESC, name\nLIMIT 20;",
    ),
    (
        "Hosts und ihre Podcasts",
        "SELECT name, ->hosts->podcast.name AS podcasts, fn::current_standing(id).status AS status\nFROM person\nWHERE count(->hosts) > 0;",
    ),
    (
        "Welche Hosts waren selbst zu Gast?",
        "SELECT name, ->appeared_in->episode.title AS folgen\nFROM person\nWHERE count(->hosts) > 0 AND count(->appeared_in) > 0;",
    ),
    (
        "Wer war in mehr als einem Podcast?",
        "SELECT name, array::distinct(->appeared_in->episode.podcast.name) AS podcasts\nFROM person\nWHERE count(array::distinct(->appeared_in->episode.podcast)) > 1\nORDER BY name;",
    ),
    (
        "Die häufigsten Gäste",
        "SELECT in.name AS gast, count() AS auftritte\nFROM appeared_in\nGROUP BY gast\nORDER BY auftritte DESC, gast\nLIMIT 10;",
    ),
    (
        "Werke aus dem Jahr 2026",
        "SELECT title, kind, publisher, <-wrote<-person.name AS von\nFROM publication\nWHERE year = 2026\nORDER BY title;",
    ),
    (
        "Gemeinsame Werke",
        "SELECT title, year, <-wrote<-person.name AS von\nFROM publication\nWHERE count(<-wrote) > 1;",
    ),
    (
        "Achsen-Mittelwerte je Podcast",
        "SELECT podcast, count() AS gaeste, math::mean(s.lr) AS lr, math::mean(s.la) AS la, math::mean(s.ki) AS ki\nFROM (SELECT podcast.name AS podcast, fn::current_standing(gast) AS s\n  FROM array::distinct(SELECT in AS gast, out.podcast AS podcast FROM appeared_in))\nWHERE s.status = \"eingeordnet\"\nGROUP BY podcast;",
    ),
    (
        "Folgen pro Podcast",
        "SELECT podcast.name AS podcast, count() AS folgen\nFROM episode\nGROUP BY podcast;",
    ),
    (
        "Wer sprach in Folgen mit „Trump“ im Titel?",
        "SELECT out.title AS folge, in.name AS gast\nFROM appeared_in\nWHERE out.title CONTAINS \"Trump\"\nORDER BY folge\nLIMIT 20;",
    ),
    (
        "Personen mit AfD-Bezug in Rolle oder Umfeld",
        "SELECT name, identity, affiliation\nFROM person\nWHERE identity CONTAINS \"AfD\" OR affiliation CONTAINS \"AfD\";",
    ),
    (
        "Welche Themen haben die meisten belegten Positionen?",
        "SELECT topic, count() AS n\nFROM stance\nWHERE standing.round = \"r3\"\nGROUP BY topic\nORDER BY n DESC;",
    ),
    (
        "Belegte Positionen zu Ukraine und Russland",
        "SELECT person.name AS name, position, date, source\nFROM stance\nWHERE standing.round = \"r3\" AND topic = \"ukraine_russland\"\nORDER BY date DESC\nLIMIT 20;",
    ),
    (
        "Begründung, geprüfte Fakten und Quellen einer Person",
        "SELECT person.name AS name, round, evidence, note, verified, sources\nFROM standing\nWHERE person = person:michel_abdollahi\nORDER BY assessed_at DESC;",
    ),
];
