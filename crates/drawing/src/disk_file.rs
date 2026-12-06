//! One exchange between a Drawing and its Disk File (ADR-0040): the pure
//! decision both clients call when a tied Drawing autosaves, is opened or the
//! app comes to the front. It does no I/O; the client reads the bytes first
//! and writes what [`exchange`] returns.
//!
//! - Only the side that changed since the last exchange is taken over by the
//!   other. If both changed, they merge per Element with [`merge_drawings`]
//!   against the last-exchanged bytes (the Disk File wins a key both changed).
//! - Sides are compared by content, not bytes, so a file that is only laid out
//!   differently is never rewritten.
//! - The result carries the Drawing's Item ID (ADR-0019); a Disk File without
//!   it gets it with the first write, in the app's usual file format.

use crate::item_id;
use crate::merge::{equivalent_drawings, merge_drawings};

/// What one exchange decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiskExchange {
    /// Both sides now hold the same Drawing, `last_exchanged`, which the
    /// client keeps for the next exchange. `app` and `disk` are the bytes to
    /// write to that side, `None` if it already holds the result.
    Exchanged {
        app: Option<Vec<u8>>,
        disk: Option<Vec<u8>>,
        last_exchanged: Vec<u8>,
    },
    /// The Disk File is gone: the tie ends, the app copy stays as it is.
    TieEnded,
    /// The Disk File (or the app copy) is no Drawing: nothing is overwritten.
    NotADrawing,
}

/// Decides the exchange of the Drawing `app` with its Disk File `disk` (`None`
/// if it is gone), given the bytes at the last exchange (`None` on the first
/// one after Open or Save As, which merges as without a base).
pub fn exchange(app: &[u8], disk: Option<&[u8]>, last_exchanged: Option<&[u8]>) -> DiskExchange {
    let Some(disk) = disk else {
        return DiskExchange::TieEnded;
    };
    if !crate::is_drawing(disk) || !crate::is_drawing(app) {
        return DiskExchange::NotADrawing;
    }
    let unchanged =
        |side: &[u8]| last_exchanged.is_some_and(|last| equivalent_drawings(side, last));

    let mut result = if unchanged(disk) {
        app.to_vec()
    } else if unchanged(app) {
        disk.to_vec()
    } else {
        match merge_drawings(last_exchanged, app, disk) {
            Ok(merged) => merged,
            Err(_) => return DiskExchange::NotADrawing,
        }
    };

    // The tie belongs to the app copy's Drawing, whatever the file held.
    if let Some(id) = item_id::of(app)
        && item_id::of(&result) != Some(id.clone())
        && let Ok(with_id) = item_id::with(&result, &id)
    {
        result = with_id;
    }

    let to_write = |side: &[u8]| (!equivalent_drawings(side, &result)).then(|| result.clone());
    DiskExchange::Exchanged {
        app: to_write(app),
        disk: to_write(disk),
        last_exchanged: result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_base::json::{Value, parse};

    const ID: &str = "k3j7x2m4q5ab";

    fn element(id: &str, version: u32) -> String {
        format!(
            r#"{{"id":"{id}","type":"rectangle","version":{version},"versionNonce":1,"index":"a{id}","isDeleted":false}}"#
        )
    }

    /// A Drawing with the Item ID `ID` (unless `id` says otherwise) and one
    /// `(element id, version)` per Element.
    fn drawing(id: Option<&str>, elements: &[(&str, u32)], app_state: &str) -> Vec<u8> {
        let elements: Vec<String> = elements.iter().map(|(i, v)| element(i, *v)).collect();
        let id = id.map_or(String::new(), |id| format!(r#""id":"{id}","#));
        format!(
            r#"{{"type":"excalidraw","version":2,{id}"elements":[{}],"appState":{app_state},"files":{{}}}}"#,
            elements.join(",")
        )
        .into_bytes()
    }

    fn plain(elements: &[(&str, u32)]) -> Vec<u8> {
        drawing(Some(ID), elements, "{}")
    }

    fn versions(bytes: &[u8]) -> Vec<(String, u64)> {
        let Value::Object(root) = parse(std::str::from_utf8(bytes).unwrap()).unwrap() else {
            panic!("not an object")
        };
        let Some(Value::Array(elements)) = root.get("elements") else {
            panic!("no elements")
        };
        elements
            .iter()
            .map(|e| {
                (
                    e.get("id").unwrap().as_str().unwrap().to_owned(),
                    e.get("version").unwrap().as_f64().unwrap() as u64,
                )
            })
            .collect()
    }

    fn app_state_of(bytes: &[u8]) -> Value {
        let Value::Object(root) = parse(std::str::from_utf8(bytes).unwrap()).unwrap() else {
            panic!("not an object")
        };
        root.get("appState").unwrap().clone()
    }

    fn exchanged(result: DiskExchange) -> (Option<Vec<u8>>, Option<Vec<u8>>, Vec<u8>) {
        match result {
            DiskExchange::Exchanged {
                app,
                disk,
                last_exchanged,
            } => (app, disk, last_exchanged),
            other => panic!("expected an exchange, got {other:?}"),
        }
    }

    #[test]
    fn nothing_changed_writes_nothing() {
        let same = plain(&[("a", 1)]);
        let (app, disk, last) = exchanged(exchange(&same, Some(&same), Some(&same)));
        assert_eq!((app, disk), (None, None));
        assert_eq!(last, same);
    }

    #[test]
    fn a_different_layout_is_no_change() {
        let last = plain(&[("a", 1)]);
        let relaid = String::from_utf8(last.clone())
            .unwrap()
            .replace(",", ",\n  ")
            .into_bytes();
        let (app, disk, _) = exchanged(exchange(&last, Some(&relaid), Some(&last)));
        assert_eq!((app, disk), (None, None));
    }

    #[test]
    fn only_the_app_changed_writes_it_to_the_disk_file_as_is() {
        let last = plain(&[("a", 1)]);
        let app_copy = plain(&[("a", 2)]);
        let (app, disk, new_last) = exchanged(exchange(&app_copy, Some(&last), Some(&last)));
        assert_eq!(app, None);
        assert_eq!(disk, Some(app_copy.clone()));
        assert_eq!(new_last, app_copy);
    }

    #[test]
    fn only_the_disk_file_changed_becomes_the_app_copy() {
        let last = plain(&[("a", 1)]);
        let on_disk = plain(&[("a", 1), ("b", 1)]);
        let (app, disk, new_last) = exchanged(exchange(&last, Some(&on_disk), Some(&last)));
        assert_eq!(app, Some(on_disk.clone()));
        assert_eq!(disk, None);
        assert_eq!(new_last, on_disk);
    }

    #[test]
    fn both_changed_merges_per_element_and_each_side_gets_the_result() {
        let last = plain(&[("a", 1), ("b", 1)]);
        let app_copy = plain(&[("a", 2), ("b", 1)]);
        let on_disk = plain(&[("a", 1), ("b", 3)]);
        let (app, disk, new_last) = exchanged(exchange(&app_copy, Some(&on_disk), Some(&last)));
        let expected = vec![("a".to_owned(), 2), ("b".to_owned(), 3)];
        assert_eq!(versions(&app.unwrap()), expected);
        assert_eq!(versions(&disk.unwrap()), expected);
        assert_eq!(versions(&new_last), expected);
    }

    #[test]
    fn a_side_that_already_holds_the_merge_is_not_written() {
        let last = plain(&[("a", 1)]);
        let app_copy = plain(&[("a", 1), ("b", 1)]);
        let on_disk = plain(&[("a", 2)]);
        let both = plain(&[("a", 2), ("b", 1)]);
        let (app, disk, _) = exchanged(exchange(&app_copy, Some(&on_disk), Some(&last)));
        assert!(app.is_some() && disk.is_some());
        let (app, disk, _) = exchanged(exchange(&both, Some(&on_disk), Some(&app_copy)));
        assert_eq!(app, None);
        assert_eq!(versions(&disk.unwrap()), versions(&both));
    }

    #[test]
    fn app_state_merges_against_the_last_exchange() {
        let last = drawing(Some(ID), &[], r#"{"a":1,"b":1}"#);
        let app_copy = drawing(Some(ID), &[], r#"{"a":2,"b":1}"#);
        let on_disk = drawing(Some(ID), &[], r#"{"a":1,"b":2}"#);
        let (_, _, new_last) = exchanged(exchange(&app_copy, Some(&on_disk), Some(&last)));
        assert_eq!(app_state_of(&new_last), parse(r#"{"a":2,"b":2}"#).unwrap());
    }

    #[test]
    fn without_last_exchanged_bytes_it_merges_without_a_base() {
        let app_copy = drawing(Some(ID), &[("a", 1)], r#"{"k":1}"#);
        let on_disk = drawing(Some(ID), &[("b", 1)], r#"{"k":2}"#);
        let (app, disk, new_last) = exchanged(exchange(&app_copy, Some(&on_disk), None));
        assert!(app.is_some() && disk.is_some());
        assert_eq!(
            versions(&new_last),
            vec![("a".to_owned(), 1), ("b".to_owned(), 1)]
        );
        // The Disk File wins a key both sides have, as the remote side.
        assert_eq!(app_state_of(&new_last), parse(r#"{"k":2}"#).unwrap());
    }

    #[test]
    fn without_last_exchanged_bytes_equal_sides_write_nothing() {
        let same = plain(&[("a", 1)]);
        let (app, disk, _) = exchanged(exchange(&same, Some(&same), None));
        assert_eq!((app, disk), (None, None));
    }

    #[test]
    fn a_missing_disk_file_ends_the_tie() {
        let app_copy = plain(&[("a", 1)]);
        assert_eq!(
            exchange(&app_copy, None, Some(&app_copy)),
            DiskExchange::TieEnded
        );
    }

    #[test]
    fn a_disk_file_that_is_no_drawing_is_reported() {
        let app_copy = plain(&[("a", 1)]);
        for junk in [&b"not json"[..], br#"{"type":"other"}"#, b""] {
            assert_eq!(
                exchange(&app_copy, Some(junk), Some(&app_copy)),
                DiskExchange::NotADrawing
            );
        }
    }

    #[test]
    fn a_disk_file_without_the_item_id_gets_it_once() {
        let app_copy = plain(&[("a", 1)]);
        let on_disk = drawing(None, &[("a", 1)], "{}");
        let (app, disk, last) = exchanged(exchange(&app_copy, Some(&on_disk), Some(&on_disk)));
        assert_eq!(app, None);
        let written = disk.expect("the id is written");
        assert_eq!(item_id::of(&written).unwrap().to_string(), ID);
        assert_eq!(last, written);

        // Next time, nothing is left to write.
        let (app, disk, _) = exchanged(exchange(&app_copy, Some(&written), Some(&last)));
        assert_eq!((app, disk), (None, None));
    }

    #[test]
    fn an_outside_edit_that_dropped_the_item_id_keeps_the_drawings() {
        let last = plain(&[("a", 1)]);
        let on_disk = drawing(None, &[("a", 2)], "{}");
        let (app, disk, new_last) = exchanged(exchange(&last, Some(&on_disk), Some(&last)));
        for bytes in [app.unwrap(), disk.unwrap(), new_last] {
            assert_eq!(item_id::of(&bytes).unwrap().to_string(), ID);
            assert_eq!(versions(&bytes), vec![("a".to_owned(), 2)]);
        }
    }

    #[test]
    fn the_id_is_written_in_the_apps_usual_format() {
        let mut editor = crate::Editor::new();
        editor.load(&plain(&[("a", 1)])).unwrap();
        let app_copy = editor.save();
        let on_disk = drawing(None, &[("a", 1)], "{}");
        let (_, disk, _) = exchanged(exchange(&app_copy, Some(&on_disk), Some(&on_disk)));
        assert_eq!(disk.unwrap(), app_copy);
        assert!(app_copy.starts_with(b"{\n  \"type\""));
    }
}
