//! Mechanical rules: changes that need no judgement. They run before agents see the texts (so the
//! review only shows what an agent decided) and each change they make is recorded as a decision
//! `by: rule`. Also the text checks the review uses.

use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde_json::Value;

use crate::record::AXIS_NAMES;

pub struct Rule {
    pub name: &'static str,
    pub about: &'static str,
    /// Applied to each text field (evidence, note) of a record.
    pub text: fn(&str) -> String,
    /// Only for what agents see; the stored text keeps it (e.g. hiding old values for blind rescoring).
    pub view_only: bool,
}

pub const RULES: [Rule; 2] = [
    Rule {
        name: "axis-names",
        about: "Achsenkürzel ausschreiben (ki → kollektivistisch–individualistisch …), Zahl danach mit Dezimalkomma und −",
        text: axis_names,
        view_only: false,
    },
    Rule {
        name: "hide-values",
        about: "Für die Bearbeiter: Achsenwerte aus den Texten entfernen (verblindete Neueinordnung)",
        text: hide_values,
        view_only: true,
    },
];

pub fn find(name: &str) -> Result<&'static Rule, String> {
    RULES.iter().find(|r| r.name == name).ok_or_else(|| {
        format!(
            "unbekannte Regel {name}; vorhanden: {}",
            RULES.iter().map(|r| r.name).collect::<Vec<_>>().join(", ")
        )
    })
}

const CODE: &str = r"\b(ki|la|hd|ip|ur|lr)\b";
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(CODE).unwrap());
static CODE_NUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"{CODE}(\s*[:=]?\s*)([−+-]?\d+(?:[.,]\d+)?)?")).unwrap());
static NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[−+-]?\d+[.,]\d").unwrap());

fn name_of(code: &str) -> &'static str {
    AXIS_NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| *n)
        .unwrap_or("")
}

/// `-0.9` → `−0,9`, `+1.2` → `+1,2`.
pub fn german_number(n: &str) -> String {
    n.replace('-', "−").replace('.', ",")
}

fn sentence_start(text: &str, at: usize) -> bool {
    let before = text[..at].trim_end();
    before.is_empty()
        || before.ends_with(['.', ':', '!', '?', '\n'])
        || text[..at].ends_with("\n\n")
}

/// Axis codes written out. Words like „Urteil“ or the French „la“ inside a quote are untouched
/// only as far as word boundaries tell; the review shows every change.
pub fn axis_names(text: &str) -> String {
    CODE_NUM
        .replace_all(text, |c: &Captures| {
            let m = c.get(0).unwrap();
            let code = &c[1];
            let mut name = name_of(code).to_string();
            if sentence_start(text, m.start()) {
                let mut ch = name.chars();
                name = ch
                    .next()
                    .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
                    .unwrap_or(name);
            }
            match c.get(3) {
                Some(n) => format!(
                    "{name}{}{}",
                    c.get(2).map_or("", |s| s.as_str()),
                    german_number(n.as_str())
                ),
                None => format!("{name}{}", c.get(2).map_or("", |s| s.as_str())),
            }
        })
        .into_owned()
}

fn hide_values(text: &str) -> String {
    static VALUE: LazyLock<Regex> = LazyLock::new(|| {
        let names = AXIS_NAMES
            .iter()
            .map(|(c, n)| format!("{c}|{}", regex::escape(n)))
            .collect::<Vec<_>>()
            .join("|");
        Regex::new(&format!(
            r"(?i)\b({names})\b\s*[:=]?\s*[−+-]?\d+(?:[.,]\d+)?(\s*→\s*[−+-]?\d+(?:[.,]\d+)?)?"
        ))
        .unwrap()
    });
    static BARE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\(\s*[−+-]?\d+[.,]\d\s*\)").unwrap());
    let t = VALUE.replace_all(text, |c: &Captures| c[1].to_string());
    BARE.replace_all(&t, "").into_owned()
}

/// Codes left in a text.
pub fn codes(text: &str) -> Vec<String> {
    CODE_RE
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect()
}

fn numbers(text: &str) -> Vec<String> {
    let mut v: Vec<String> = NUM
        .find_iter(text)
        .map(|m| {
            m.as_str()
                .replace(',', ".")
                .replace('−', "-")
                .trim_start_matches('+')
                .to_string()
        })
        .collect();
    v.sort();
    v
}

/// Numbers in `before` that are missing in `after`.
pub fn lost_numbers(before: &str, after: &str) -> Vec<String> {
    let mut left = numbers(after);
    let mut lost = vec![];
    for n in numbers(before) {
        match left.iter().position(|x| *x == n) {
            Some(i) => {
                left.remove(i);
            }
            None => lost.push(n),
        }
    }
    lost
}

/// Apply rules to a record's texts; returns the changed record and which rules changed which field.
pub fn apply(rules: &[&Rule], r: &Value, view: bool) -> (Value, Vec<(String, &'static str)>) {
    let mut out = r.clone();
    let mut changed = vec![];
    for rule in rules {
        if rule.view_only && !view {
            continue;
        }
        for f in ["evidence", "note"] {
            if let Some(t) = out[f].as_str() {
                let new = (rule.text)(t);
                if new != t {
                    out[f] = Value::String(new);
                    changed.push((f.to_string(), rule.name));
                }
            }
        }
    }
    (out, changed)
}

/// A short word-level diff: changed passages with a few words of context, `[-old-]{+new+}`.
pub fn word_diff(a: &str, b: &str) -> String {
    let aw: Vec<&str> = a.split_inclusive(char::is_whitespace).collect();
    let bw: Vec<&str> = b.split_inclusive(char::is_whitespace).collect();
    if aw.len() * bw.len() > 4_000_000 {
        return format!("[-{a}-]\n{{+{b}+}}");
    }
    // LCS table.
    let (n, m) = (aw.len(), bw.len());
    let mut t = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i][j] = if aw[i] == bw[j] {
                t[i + 1][j + 1] + 1
            } else {
                t[i + 1][j].max(t[i][j + 1])
            };
        }
    }
    // Ops: (kind, word); 0 same, 1 deleted, 2 inserted.
    let mut ops = vec![];
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && aw[i] == bw[j] {
            ops.push((0, aw[i]));
            i += 1;
            j += 1;
        } else if j < m && (i == n || t[i][j + 1] >= t[i + 1][j]) {
            ops.push((2, bw[j]));
            j += 1;
        } else {
            ops.push((1, aw[i]));
            i += 1;
        }
    }
    const CONTEXT: usize = 6;
    let near: Vec<bool> = (0..ops.len())
        .map(|k| {
            ops[k.saturating_sub(CONTEXT)..(k + CONTEXT + 1).min(ops.len())]
                .iter()
                .any(|o| o.0 != 0)
        })
        .collect();
    let mut out = String::new();
    let mut k = 0;
    let mut gap = false;
    while k < ops.len() {
        if !near[k] {
            gap = true;
            k += 1;
            continue;
        }
        if gap && !out.is_empty() {
            out.push_str(" … ");
        }
        gap = false;
        let kind = ops[k].0;
        let mut run = String::new();
        while k < ops.len() && near[k] && ops[k].0 == kind {
            run.push_str(ops[k].1);
            k += 1;
        }
        match kind {
            0 => out.push_str(&run),
            1 => out.push_str(&format!("[-{}-] ", run.trim_end())),
            _ => out.push_str(&format!("{{+{}+}} ", run.trim_end())),
        }
    }
    out.trim().replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(
            axis_names("la +0.6: Fordert"),
            "Liberal–autoritär +0,6: Fordert"
        );
        assert_eq!(
            axis_names("Profil (ki -0.9)."),
            "Profil (kollektivistisch–individualistisch −0,9)."
        );
        assert_eq!(axis_names("Urteil la"), "Urteil liberal–autoritär");
        assert_eq!(axis_names("Das Urteil"), "Das Urteil");
    }

    #[test]
    fn hidden() {
        assert_eq!(hide_values("la +0.6: Fordert (−0,4)"), "la: Fordert ");
        assert_eq!(
            hide_values("liberal–autoritär +0,8 → +0,5."),
            "liberal–autoritär."
        );
    }

    #[test]
    fn lost() {
        assert_eq!(lost_numbers("a −0.5 b 1,2", "a −0,5"), vec!["1.2"]);
    }

    #[test]
    fn diff() {
        let d = word_diff("eins zwei drei vier", "eins zwei DREI vier");
        assert!(d.contains("[-drei-]") && d.contains("{+DREI+}"), "{d}");
    }
}
