//! The ported Minecraft versions this launcher accepts: every completed version from
//! 26.2 down to 1.20.5.
//!
//! The range itself is fixed history — the release sequence never changes — but which
//! versions in it are complete is read live from the programme's public repo: a version
//! counts as complete when its pin says so (`pins/<version>/status.json`,
//! `behaviour.closed == behaviour.total`). A version still being ported, or not started,
//! never appears, and a version appears the moment its port lands, with no launcher
//! release in between. 26.3 is out of range by the owner's word (from 26.2 down).

use std::collections::BTreeMap;

/// The programme's public repo: the source of truth for which versions are complete.
pub const PROGRAMME_REPO: &str = "KarinaFromAespa/Minecraft-in-Rust";

/// The versions the launcher accepts, newest first: the release sequence from 26.2
/// down to 1.20.5. Fixed history, so a plain list; completeness comes from the repo.
pub const RANGE: [&str; 18] = [
    "26.2", "26.1.2", "26.1.1", "26.1", "1.21.11", "1.21.10", "1.21.9", "1.21.8", "1.21.7",
    "1.21.6", "1.21.5", "1.21.4", "1.21.3", "1.21.2", "1.21.1", "1.21", "1.20.6", "1.20.5",
];

/// Whether `version` is one this launcher accepts at all.
pub fn is_in_range(version: &str) -> bool {
    RANGE.contains(&version)
}

/// Where the pin that says whether `version` is complete lives in the repo.
pub fn status_url(version: &str) -> String {
    format!("https://raw.githubusercontent.com/{PROGRAMME_REPO}/main/pins/{version}/status.json")
}

/// A pin's behaviour counts: (closed, total). None when the pin has no behaviour block.
pub fn parse_status(json: &serde_json::Value) -> Option<(u64, u64)> {
    let behaviour = json.get("behaviour")?;
    let closed = behaviour.get("closed")?.as_u64()?;
    let total = behaviour.get("total")?.as_u64()?;
    Some((closed, total))
}

/// Whether `version` is complete, from its pin's behaviour counts.
fn is_complete(json: &serde_json::Value) -> bool {
    parse_status(json).is_some_and(|(closed, total)| total > 0 && closed == total)
}

/// What the range's completeness looks like: the completed versions, newest first,
/// and the ones whose pin could not be read (version, reason).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Completion {
    pub completed: Vec<String>,
    pub missing: BTreeMap<String, String>,
}

/// The completed versions in the range, newest first, from the repo: `fetch` gets a
/// pin's JSON (the launcher's cached read, so a pin read recently is read from disk).
/// A version whose pin cannot be read is left out rather than listed on a guess; the
/// caller reports the misses in its log.
pub fn completed_versions(fetch: &dyn Fn(&str) -> Result<serde_json::Value, String>) -> Completion {
    let mut done = Vec::new();
    let mut missed = BTreeMap::new();
    for version in RANGE {
        let url = status_url(version);
        match fetch(&url) {
            Ok(json) if is_complete(&json) => done.push(version.to_string()),
            Ok(_) => {}
            Err(e) => {
                missed.insert(version.to_string(), e);
            }
        }
    }
    Completion {
        completed: done,
        missing: missed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPLETE: &str = r#"{"behaviour": {"closed": 544, "total": 544}}"#;
    const INCOMPLETE: &str = r#"{"behaviour": {"closed": 12, "total": 313}}"#;
    const EMPTY: &str = r#"{"behaviour": {"closed": 0, "total": 0}}"#;

    fn pin(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn the_range_runs_from_26_2_down_to_1_20_5() {
        assert_eq!(RANGE.first(), Some(&"26.2"));
        assert_eq!(RANGE.last(), Some(&"1.20.5"));
        assert_eq!(RANGE.len(), 18);
        assert!(!RANGE.contains(&"26.3"));
        assert!(is_in_range("1.21.7"));
        assert!(!is_in_range("1.20.4"));
    }

    #[test]
    fn status_pins_are_read_by_their_behaviour_counts() {
        assert_eq!(parse_status(&pin(COMPLETE)), Some((544, 544)));
        assert_eq!(parse_status(&pin(INCOMPLETE)), Some((12, 313)));
        assert_eq!(parse_status(&pin(EMPTY)), Some((0, 0)));
        assert_eq!(parse_status(&pin("{}")), None);
        assert_eq!(parse_status(&serde_json::json!("not json")), None);
        assert!(is_complete(&pin(COMPLETE)));
        assert!(!is_complete(&pin(INCOMPLETE)));
        assert!(!is_complete(&pin(EMPTY)));
    }

    #[test]
    fn only_complete_versions_are_listed_and_misses_are_reported() {
        let fetch = |url: &str| -> Result<serde_json::Value, String> {
            if url.ends_with("/pins/1.21.7/status.json") {
                Ok(pin(COMPLETE))
            } else if url.ends_with("/pins/1.21.3/status.json") {
                Ok(pin(INCOMPLETE))
            } else if url.ends_with("/pins/26.2/status.json") {
                Err("404".into())
            } else {
                Err("offline".into())
            }
        };
        let completion = completed_versions(&fetch);
        assert_eq!(completion.completed, ["1.21.7"]);
        assert!(completion.missing.contains_key("26.2"));
        assert!(!completion.missing.contains_key("1.21.3"));
        assert!(!completion.missing.contains_key("1.21.7"));
    }
}
