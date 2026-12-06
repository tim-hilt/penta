//! What Excalidraw draws for an image Element (`renderElement.ts` at the
//! pinned commit), as geometry: which file, where, cropped how.
//!
//! The core only describes the image. Decoding the file is the client's job
//! (ADR-0003, ADR-0008). The placeholder it shows while it has no pixels for
//! the file is described here too, as paths (`placeholder`); whether pixels
//! exist stays the client's knowledge.

use crate::geometry::{Geometry, Image};
use crate::placeholder;
use crate::scene::Element;
use crate::shape::corner_radius;

/// Adds the image `element` to `geometry`.
/// Its placeholder is in the dark colours if `dark`.
pub(crate) fn draw(element: &Element, dark: bool, geometry: &mut Geometry) {
    let (scale_x, scale_y) = element.image_scale();
    let (u0, v0, u1, v1) = element.image_crop().unwrap_or((0.0, 0.0, 1.0, 1.0));
    let (width, height) = (element.width(), element.height());
    let corner_radius = element
        .roundness()
        .map_or(0.0, |roundness| corner_radius(width.min(height), roundness));
    // Positions in the record are filled in by the geometry.
    geometry.image(
        element.file_id().unwrap_or_default(),
        Image {
            element: element.handle(),
            version: element.version(),
            part_index: 0,
            file_id_start: 0,
            file_id_len: 0,
            status: element.image_status() as u32,
            opacity: element.opacity() as f32,
            x: element.x() as f32,
            y: element.y() as f32,
            width: width as f32,
            height: height as f32,
            angle: element.angle() as f32,
            scale_x: scale_x as f32,
            scale_y: scale_y as f32,
            u0: u0 as f32,
            v0: v0 as f32,
            u1: u1 as f32,
            v1: v1 as f32,
            corner_radius: corner_radius as f32,
            placeholder_start: 0,
            placeholder_count: 0,
        },
    );
    placeholder::draw(geometry, width as f32, height as f32, dark);
}

#[cfg(test)]
mod tests {
    //! Image Elements (ADR-0003, ADR-0008), tested through `Editor`: the core
    //! describes an image by file id, placement, crop and scale, hands out the
    //! bytes of the file untouched, and never decodes them; clients do that.

    use crate::test_support as common;

    use crate::{Editor, Geometry, Image, ImageStatus, Part, PartKind, Verb};
    use common::editor_with_element;
    use penta_base::json::parse;

    const PHOTO: &str = r#""id":"i","type":"image","x":100,"y":50,"width":200,"height":100,
    "fileId":"f1","status":"saved","scale":[1,1],"crop":null,"opacity":50"#;

    fn only_image(geometry: &Geometry) -> Image {
        assert_eq!(geometry.images().len(), 1);
        geometry.images()[0]
    }

    /// The parts drawn in z-order: all but the placeholders.
    fn z_order_parts(geometry: &Geometry) -> Vec<Part> {
        let all = geometry.parts().iter();
        all.filter(|p| p.kind != PartKind::Placeholder as u32)
            .copied()
            .collect()
    }

    // --- What is drawn ----------------------------------------------------------

    #[test]
    fn an_image_is_described_by_file_and_placement_not_by_paths() {
        let geometry = editor_with_element(PHOTO).geometry();

        assert!(
            z_order_parts(&geometry).is_empty(),
            "no box around an image"
        );
        let image = only_image(&geometry);
        assert_eq!(geometry.image_file_id(&image), "f1");
        assert_eq!(image.status, ImageStatus::Saved as u32);
        assert_eq!((image.x, image.y), (100.0, 50.0));
        assert_eq!((image.width, image.height), (200.0, 100.0));
        assert_eq!(image.angle, 0.0);
        assert_eq!(image.opacity, 0.5);
    }

    #[test]
    fn an_uncropped_image_shows_the_whole_file() {
        let image = only_image(&editor_with_element(PHOTO).geometry());

        assert_eq!(
            (image.u0, image.v0, image.u1, image.v1),
            (0.0, 0.0, 1.0, 1.0)
        );
    }

    #[test]
    fn a_crop_selects_a_part_of_the_file_in_fractions_of_its_size() {
        // Crop rectangles are in pixels of the natural image, 400 x 200 here.
        let geometry = editor_with_element(
            r#""id":"i","type":"image","x":0,"y":0,"width":100,"height":50,"fileId":"f1",
        "crop":{"x":100,"y":50,"width":200,"height":100,"naturalWidth":400,"naturalHeight":200}"#,
        )
        .geometry();

        let image = only_image(&geometry);
        assert_eq!(
            (image.u0, image.v0, image.u1, image.v1),
            (0.25, 0.25, 0.75, 0.75)
        );
    }

    #[test]
    fn a_crop_of_a_zero_sized_file_is_ignored_rather_than_dividing_by_zero() {
        let image = only_image(
            &editor_with_element(
                r#""id":"i","type":"image","width":10,"height":10,"fileId":"f1",
            "crop":{"x":0,"y":0,"width":5,"height":5,"naturalWidth":0,"naturalHeight":0}"#,
            )
            .geometry(),
        );

        assert_eq!(
            (image.u0, image.v0, image.u1, image.v1),
            (0.0, 0.0, 1.0, 1.0)
        );
    }

    #[test]
    fn flipped_images_carry_their_scale_and_rotation() {
        let image = only_image(
            &editor_with_element(
                r#""id":"i","type":"image","width":10,"height":10,"fileId":"f1",
            "scale":[-1,1],"angle":0.5"#,
            )
            .geometry(),
        );

        assert_eq!((image.scale_x, image.scale_y), (-1.0, 1.0));
        assert_eq!(image.angle, 0.5);
    }

    #[test]
    fn rounded_images_say_how_much_to_round_their_corners() {
        let rounded = |roundness: &str| {
            only_image(
                &editor_with_element(&format!(
                    r#""id":"i","type":"image","width":200,"height":100,"fileId":"f1",
                "roundness":{roundness}"#
                ))
                .geometry(),
            )
            .corner_radius
        };

        assert_eq!(rounded(r#"{"type":2}"#), 25.0);
        assert_eq!(rounded(r#"{"type":3}"#), 25.0);
        assert_eq!(rounded("null"), 0.0);
        assert_eq!(
            only_image(&editor_with_element(PHOTO).geometry()).corner_radius,
            0.0
        );
    }

    #[test]
    fn an_image_without_a_file_id_or_a_status_is_still_described() {
        let geometry =
            editor_with_element(r#""id":"i","type":"image","width":10,"height":10,"fileId":null"#)
                .geometry();

        let image = only_image(&geometry);
        assert_eq!(geometry.image_file_id(&image), "");
        assert_eq!(image.status, ImageStatus::Pending as u32);
    }

    #[test]
    fn the_status_of_a_failed_image_is_passed_on() {
        let image = only_image(
            &editor_with_element(
                r#""id":"i","type":"image","width":10,"height":10,"fileId":"f1","status":"error""#,
            )
            .geometry(),
        );

        assert_eq!(image.status, ImageStatus::Error as u32);
    }

    #[test]
    fn deleted_images_are_not_drawn() {
        let geometry = editor_with_element(&format!(r#"{PHOTO},"isDeleted":true"#)).geometry();

        assert!(geometry.images().is_empty());
    }

    #[test]
    fn an_image_changes_version_with_its_element() {
        let version = |v: u32| {
            only_image(&editor_with_element(&format!(r#"{PHOTO},"version":{v}"#)).geometry())
                .version
        };

        assert_eq!(version(3), 3);
        assert_ne!(version(3), version(4));
    }

    #[test]
    fn images_are_drawn_in_z_order_with_the_paths_around_them() {
        let mut editor = Editor::new();
        editor
            .load(
                br#"{"type":"excalidraw","version":2,"elements":[
            {"id":"a","type":"rectangle","width":10,"height":10},
            {"id":"i","type":"image","width":10,"height":10,"fileId":"f1"},
            {"id":"b","type":"rectangle","x":50,"width":10,"height":10}]}"#,
            )
            .unwrap();
        let geometry = editor.geometry();

        let image = only_image(&geometry);
        let at = image.part_index as usize;
        let before = &geometry.parts()[..at];
        let after: Vec<Part> = z_order_parts(&geometry)[at..].to_vec();
        assert!(!before.is_empty() && !after.is_empty());
        assert!(
            before
                .iter()
                .chain(&after)
                .all(|p| p.kind == PartKind::Stroke as u32)
        );
        assert!(before.iter().all(|p| p.element == 0));
        assert!(after.iter().all(|p| p.element == 2));
        assert_eq!(image.element, 1);
    }

    // --- Placeholder -------------------------------------------------------------

    /// The placeholder parts of the only image, with their points.
    fn placeholder(editor: &Editor) -> Vec<(Part, Vec<(f32, f32)>)> {
        let geometry = editor.geometry();
        let image = only_image(&geometry);
        let (start, count) = (
            image.placeholder_start as usize,
            image.placeholder_count as usize,
        );
        geometry.parts()[start..start + count]
            .iter()
            .map(|part| {
                assert_eq!(part.kind, PartKind::Placeholder as u32);
                assert_eq!((part.element, part.version), (image.element, image.version));
                let at = part.coord_start as usize;
                let verbs =
                    &geometry.verbs()[part.verb_start as usize..][..part.verb_count as usize];
                let n: usize = verbs
                    .iter()
                    .map(|&v| Verb::from_byte(v).unwrap().coord_count())
                    .sum();
                let points = geometry.coords()[at..at + n]
                    .chunks(2)
                    .map(|c| (c[0], c[1]))
                    .collect();
                (*part, points)
            })
            .collect()
    }

    fn photo_of_size(width: u32, height: u32, extra: &str) -> Editor {
        editor_with_element(&format!(
            r#""id":"i","type":"image","width":{width},"height":{height},"fileId":"f1"{extra}"#
        ))
    }

    /// Smallest and largest of `points` along an axis, as `(min, max)`.
    fn extent(points: &[(f32, f32)], axis: impl Fn(&(f32, f32)) -> f32) -> (f32, f32) {
        let values: Vec<f32> = points.iter().map(axis).collect();
        (
            values.iter().copied().fold(f32::MAX, f32::min),
            values.iter().copied().fold(f32::MIN, f32::max),
        )
    }

    #[test]
    fn the_placeholder_is_a_grey_box_in_the_images_own_frame_with_the_images_opacity() {
        let parts = placeholder(&photo_of_size(
            100,
            60,
            r#","x":40,"y":9,"angle":1,"opacity":50"#,
        ));

        let (box_part, box_points) = &parts[0];
        assert_eq!(box_part.color, 0xe7e7_e7ff);
        assert_eq!(box_part.opacity, 0.5);
        assert_eq!(box_part.fill_rule, 0);
        assert_eq!(
            box_points,
            &[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)]
        );
    }

    #[test]
    fn the_icons_follow_the_box_in_grey_a_picture_then_the_crossed_out_one() {
        let parts = placeholder(&photo_of_size(100, 60, ""));

        assert_eq!(parts.len(), 1 + 1 + 2);
        assert!(parts[1..].iter().all(|(p, _)| p.color == 0x8888_88ff));
    }

    #[test]
    fn the_picture_icon_is_centred_with_40_percent_of_the_shorter_side() {
        let parts = placeholder(&photo_of_size(200, 100, ""));

        // The artwork spans its 512 box, less 64 above and below: 40 wide, 35 tall.
        let (x0, x1) = extent(&parts[1].1, |p| p.0);
        let (y0, y1) = extent(&parts[1].1, |p| p.1);
        assert!(
            (x0 - 80.0).abs() < 1e-3 && (x1 - 120.0).abs() < 1e-3,
            "{x0} {x1}"
        );
        assert!((y0 - (30.0 + 64.0 / 512.0 * 40.0)).abs() < 1e-3, "{y0}");
        assert!((y1 - (70.0 - 64.0 / 512.0 * 40.0)).abs() < 1e-3, "{y1}");
    }

    #[test]
    fn the_icon_is_never_larger_than_100_scene_units() {
        let parts = placeholder(&photo_of_size(1000, 1000, ""));

        let (x0, x1) = extent(&parts[1].1, |p| p.0);
        assert!((x1 - x0 - 100.0).abs() < 1e-3, "{}", x1 - x0);
    }

    #[test]
    fn the_crossed_out_icon_is_a_picture_and_a_ban_sign_inside_the_same_square() {
        let parts = placeholder(&photo_of_size(200, 100, r#","status":"error""#));

        // 40 wide at (80, 30): the 668 unit artwork's picture ends at 124.825 + 512 * 0.81709.
        let square = |points: &[(f32, f32)]| {
            let (x0, x1) = extent(points, |p| p.0);
            let (y0, y1) = extent(points, |p| p.1);
            (x0, y0, x1, y1)
        };
        let scale = 40.0 / 668.0;
        let picture = square(&parts[2].1);
        assert!(
            (picture.0 - (80.0 + 124.825 * scale)).abs() < 1e-3,
            "{picture:?}"
        );
        assert!(
            (picture.2 - (80.0 + (124.825 + 512.0 * 0.81709) * scale)).abs() < 1e-2,
            "{picture:?}"
        );
        let ban = square(&parts[3].1);
        assert!(
            (ban.0 - (80.0 + (506.822 + 8.0 * 0.30366) * scale)).abs() < 1e-3,
            "{ban:?}"
        );
        assert!(
            (ban.3 - (30.0 + (60.065 + 504.0 * 0.30366) * scale)).abs() < 1e-3,
            "{ban:?}"
        );
    }

    #[test]
    fn an_empty_box_has_no_icon() {
        for (width, height) in [(100, 0), (0, 100)] {
            let parts = placeholder(&photo_of_size(width, height, ""));
            assert_eq!(parts.len(), 1, "{width}x{height}");
        }
    }

    #[test]
    fn the_placeholder_is_in_excalidraws_dark_greys_in_dark_mode() {
        let mut editor = photo_of_size(100, 60, "");
        editor.set_dark_mode(true);

        let parts = placeholder(&editor);

        assert_eq!(parts[0].0.color, 0x2e2e_2eff);
        assert_eq!(parts[1].0.color, 0x8888_88ff);
    }

    #[test]
    fn placeholder_parts_stay_with_their_image_among_other_elements() {
        let mut editor = Editor::new();
        editor
            .load(
                br#"{"type":"excalidraw","version":2,"elements":[
            {"id":"i","type":"image","width":10,"height":10,"fileId":"f1"},
            {"id":"j","type":"image","width":10,"height":10,"fileId":"f2"}]}"#,
            )
            .unwrap();
        let geometry = editor.geometry();

        let [first, second] = geometry.images() else {
            panic!("two images")
        };
        assert_eq!(first.placeholder_start, 0);
        assert_eq!(second.placeholder_start, first.placeholder_count);
        let owner = |image: &Image| {
            geometry.parts()[image.placeholder_start as usize..][..image.placeholder_count as usize]
                .iter()
                .map(|p| p.element)
                .collect::<Vec<_>>()
        };
        assert!(owner(first).iter().all(|&e| e == first.element));
        assert!(owner(second).iter().all(|&e| e == second.element));
    }

    // --- Files ------------------------------------------------------------------

    const DRAWING: &str = r#"{
  "type": "excalidraw",
  "version": 2,
  "elements": [
    {"id":"i","type":"image","width":10,"height":10,"fileId":"f1"}
  ],
  "appState": {},
  "files": {
    "f1": {
      "mimeType": "image/png",
      "id": "f1",
      "dataURL": "data:image/png;base64,iVBORw0KGgo=",
      "created": 1700000000000,
      "lastRetrieved": 1700000000001
    },
    "f2": {"mimeType":"image/jpeg","id":"f2","dataURL":"data:image/jpeg;base64,/9j/4A==","created":1}
  }
}"#;

    fn loaded(drawing: &str) -> Editor {
        let mut editor = Editor::new();
        editor.load(drawing.as_bytes()).unwrap();
        editor
    }

    #[test]
    fn the_bytes_of_a_file_are_handed_out_as_stored_without_looking_at_them() {
        let editor = loaded(DRAWING);

        assert_eq!(
            editor.file_bytes("f1"),
            Some(vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])
        );
        assert_eq!(editor.file_bytes("f2"), Some(vec![0xff, 0xd8, 0xff, 0xe0]));
    }

    #[test]
    fn bytes_that_are_no_image_at_all_come_out_unchanged() {
        // The core never decodes images: whatever the data URL holds is the answer.
        let editor = loaded(
            r#"{"type":"excalidraw","elements":[],
        "files":{"x":{"dataURL":"data:image/png;base64,bm90IGFuIGltYWdl"}}}"#,
        );

        assert_eq!(editor.file_bytes("x"), Some(b"not an image".to_vec()));
    }

    #[test]
    fn a_file_that_is_missing_or_unreadable_has_no_bytes() {
        let editor = loaded(
            r#"{"type":"excalidraw","elements":[],"files":{
        "nodata":{"id":"nodata"},
        "number":{"dataURL":5},
        "plain":{"dataURL":"data:text/plain,hello"},
        "broken":{"dataURL":"data:image/png;base64,@@@@"}}}"#,
        );

        for id in ["absent", "nodata", "number", "plain", "broken"] {
            assert_eq!(editor.file_bytes(id), None, "{id}");
        }
        assert_eq!(Editor::new().file_bytes("f1"), None);
    }

    #[test]
    fn files_are_saved_back_exactly_as_loaded() {
        let saved = String::from_utf8(loaded(DRAWING).save()).unwrap();

        let files = |text: &str| parse(text).unwrap().get("files").cloned().unwrap();
        assert_eq!(files(&saved), files(DRAWING));
    }

    #[test]
    fn files_of_an_unreferenced_image_are_kept_too() {
        let editor = loaded(DRAWING);
        // f2 is used by no Element; it still survives open-and-save.
        assert!(
            String::from_utf8(editor.save())
                .unwrap()
                .contains("/9j/4A==")
        );
    }
}
