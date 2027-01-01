//! Small helpers: time, JSONL files, a deterministic shuffle.

use std::io::Write as _;
use std::path::Path;

use serde_json::Value;

/// Now as `YYYY-MM-DDTHH:MM:SSZ` (UTC).
pub fn now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    datetime(secs as i64)
}

pub fn today() -> String {
    now()[..10].to_string()
}

/// Unix seconds → `YYYY-MM-DDTHH:MM:SSZ` (Howard Hinnant's civil-from-days).
pub fn datetime(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// `YYYY-MM-DD` or a full timestamp → a full UTC timestamp.
pub fn timestamp(date: &str) -> Result<String, String> {
    let ok = |s: &str| s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-';
    if !ok(date) {
        return Err(format!("Datum {date:?}: erwartet JJJJ-MM-TT"));
    }
    Ok(if date.len() == 10 {
        format!("{date}T00:00:00Z")
    } else {
        date.trim_end_matches('Z').to_string() + "Z"
    })
}

/// Records of a JSONL file; blank lines are skipped. Errors name the line.
pub fn read_jsonl(path: &Path) -> Result<Vec<Value>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = vec![];
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        out.push(
            serde_json::from_str(line)
                .map_err(|e| format!("{} Zeile {}: {e}", path.display(), n + 1))?,
        );
    }
    Ok(out)
}

pub fn write_jsonl(path: &Path, rows: &[Value]) -> Result<(), String> {
    let text: String = rows
        .iter()
        .map(|r| serde_json::to_string(r).unwrap() + "\n")
        .collect();
    crate::store::write(path, &text)
}

pub fn append_jsonl(path: &Path, row: &Value) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(f, "{}", serde_json::to_string(row).unwrap()).map_err(|e| e.to_string())
}

/// The same order for the same seed (splitmix64, Fisher–Yates).
pub fn shuffle<T>(v: &mut [T], seed: u64) {
    let mut s = seed;
    let mut next = || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    for i in (1..v.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dates() {
        assert_eq!(super::datetime(0), "1970-01-01T00:00:00Z");
        assert_eq!(super::datetime(1_798_761_600), "2027-01-01T00:00:00Z");
        assert_eq!(
            super::timestamp("2027-01-02").unwrap(),
            "2027-01-02T00:00:00Z"
        );
    }
}
