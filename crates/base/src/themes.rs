//! Custom Themes (ADR-0038), synced by Cloud Backing as one file per Theme:
//! `Themes/<id>.json` beside the Context folders, holding
//! `{"id","name","updated","light":{"background","text"},"dark":{…}}` with
//! colours as `#rrggbb` and `updated` in milliseconds. The latest whole Theme
//! wins; there is no per-colour merge. The chosen Theme is not in the file: it
//! is per Device.

use crate::json::{self, Value};
use std::cmp::Ordering;

/// Whether `value` is a `{"background","text"}` pair of `#rrggbb` colours.
fn is_variant(value: Option<&Value>) -> bool {
    let is_hex = |key| {
        value
            .and_then(|v| v.get(key))
            .and_then(Value::as_str)
            .is_some_and(|c| {
                c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            })
    };
    is_hex("background") && is_hex("text")
}

/// The Theme in `bytes`, if they hold one.
fn parse(bytes: &[u8]) -> Option<Value> {
    let theme = json::parse_bytes(bytes)?;
    let id = theme.get("id")?.as_str()?;
    (!id.is_empty()
        && theme.get("name")?.as_str().is_some()
        && theme.get("updated")?.as_u64().is_some()
        && is_variant(theme.get("light"))
        && is_variant(theme.get("dark")))
    .then_some(theme)
}

/// Whether `bytes` are a Custom Theme.
pub fn is_item(bytes: &[u8]) -> bool {
    parse(bytes).is_some()
}

/// Whether two Custom Themes are one Theme: they share an id. None if either isn't one.
pub fn same_item(a: &[u8], b: &[u8]) -> Option<bool> {
    Some(parse(a)?.get("id")?.as_str()? == parse(b)?.get("id")?.as_str()?)
}

/// The latest of `local` and `remote`; none if either isn't a Custom Theme.
/// Written at the same instant, the greater bytes win, so every Device picks
/// the same one. `base` isn't needed: a whole Theme is replaced.
pub fn merge(_base: Option<&[u8]>, local: &[u8], remote: &[u8]) -> Option<Vec<u8>> {
    let updated = |bytes| parse(bytes)?.get("updated")?.as_u64();
    let (l, r) = (updated(local)?, updated(remote)?);
    let winner = match l.cmp(&r) {
        Ordering::Greater => local,
        Ordering::Less => remote,
        Ordering::Equal => local.max(remote),
    };
    Some(winner.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(name: &str, updated: u64) -> Vec<u8> {
        format!(
            r##"{{"id":"custom-1","name":"{name}","updated":{updated},"light":{{"background":"#ffffff","text":"#000000"}},"dark":{{"background":"#000000","text":"#ffffff"}}}}"##
        )
        .into_bytes()
    }

    #[test]
    fn the_latest_edit_wins_whole_whichever_side_it_is_on() {
        let (old, new) = (theme("Old", 1), theme("New", 2));
        assert_eq!(merge(None, &old, &new), Some(new.clone()));
        assert_eq!(merge(None, &new, &old), Some(new));
    }

    #[test]
    fn edits_at_the_same_instant_resolve_the_same_on_both_devices() {
        let (a, b) = (theme("A", 5), theme("B", 5));
        assert_eq!(merge(None, &a, &b), merge(None, &b, &a));
    }

    #[test]
    fn only_a_complete_theme_is_an_item() {
        assert!(is_item(&theme("Mine", 1)));
        assert!(!is_item(br#"{"id":"x","name":"n","updated":1}"#));
        assert!(!is_item(
            String::from_utf8(theme("Mine", 1))
                .unwrap()
                .replace("#ffffff", "white")
                .as_bytes()
        ));
        assert!(!is_item(b"not json"));
        assert_eq!(merge(None, &theme("Mine", 1), b"{}"), None);
    }

    #[test]
    fn themes_are_one_theme_when_they_share_an_id() {
        let other = String::from_utf8(theme("Mine", 1))
            .unwrap()
            .replace("custom-1", "custom-2");
        assert_eq!(same_item(&theme("A", 1), &theme("B", 2)), Some(true));
        assert_eq!(same_item(&theme("A", 1), other.as_bytes()), Some(false));
        assert_eq!(same_item(&theme("A", 1), b"{}"), None);
    }
}
