//! The Editor and Geometry of `interface/drawing_editor.bind`, and the records of it that are not
//! the core's: the wrappers that share them, mirroring `crates/bindings/src/drawing.rs`. The logic
//! lives in `penta-drawing`.

use std::sync::{Arc, Mutex, MutexGuard};

use penta_drawing::{
    Alignment, ContextMenu, Cursor, DimensionLabel, Distribution, ExportScope, ImageFile,
    MagnifyEvent, Modifiers, PointerButton, PointerEvent, PointerKind, PointerPhase, Properties,
    Property, ScrollEvent, TextEditor, Tool, ZOrder,
};

use crate::drawing_files::LoadError;
use crate::{Measurer, TextMeasurer};

/// An image export for the client to rasterise; see [`penta_drawing::Export`].
pub struct Export {
    pub geometry: Arc<Geometry>,
    /// The Scene rectangle the image shows, in Scene units.
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What the Canvas shows; see [`penta_drawing::Viewport`].
pub struct ViewportState {
    /// Scene point at the Canvas's top-left corner.
    pub origin_x: f64,
    pub origin_y: f64,
    /// View points per Scene unit.
    pub zoom: f64,
}

impl From<penta_drawing::Viewport> for ViewportState {
    fn from(viewport: penta_drawing::Viewport) -> Self {
        let (origin_x, origin_y) = viewport.origin();
        Self {
            origin_x,
            origin_y,
            zoom: viewport.zoom(),
        }
    }
}

/// Dimensions to draw over the overlay: lines and ticks as geometry, and the numbers for the
/// client to draw in the system font; see [`penta_drawing::Dimensions`].
pub struct Dimensions {
    pub geometry: Arc<Geometry>,
    pub labels: Vec<DimensionLabel>,
    /// The colour of lines and labels, `0xRRGGBBAA`, drawn at `opacity`.
    pub color: u32,
    pub opacity: f32,
}

/// The keys held, from the bit set that the client passes: shift 1, ctrl 2, alt 4, meta 8.
fn modifiers(bits: u8) -> Modifiers {
    Modifiers {
        shift: bits & 1 != 0,
        ctrl: bits & 2 != 0,
        alt: bits & 4 != 0,
        meta: bits & 8 != 0,
    }
}

/// Handle to the core's editor; see [`penta_drawing::Editor`].
///
/// Objects are shared, so the editor sits behind a lock; the browser is single-threaded and
/// never contends for it.
pub struct Editor {
    inner: Mutex<penta_drawing::Editor>,
}

impl Editor {
    fn editor(&self) -> MutexGuard<'_, penta_drawing::Editor> {
        // A panic while holding the lock ends the app: nothing to carry on with.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn new() -> Self {
        Self {
            inner: Mutex::new(penta_drawing::Editor::new()),
        }
    }

    /// Replaces the Scene with the Drawing in `bytes`; see [`penta_drawing::Editor::load`].
    pub fn load(&self, bytes: &[u8]) -> Result<(), LoadError> {
        (self.editor().load(bytes)).map_err(|e| LoadError::Invalid {
            message: e.to_string(),
        })
    }

    pub fn save(&self) -> Vec<u8> {
        self.editor().save()
    }

    /// See [`penta_drawing::Editor::merge_synced`].
    pub fn merge_synced(&self, bytes: &[u8]) -> Result<(), LoadError> {
        (self.editor().merge_synced(bytes)).map_err(|e| LoadError::Invalid {
            message: e.to_string(),
        })
    }

    pub fn element_count(&self) -> u32 {
        self.editor().element_count() as u32
    }

    pub fn set_text_measurer(&self, measurer: Arc<dyn TextMeasurer>) {
        self.editor()
            .set_text_measurer(Arc::new(Measurer(measurer)));
    }

    pub fn viewport(&self) -> ViewportState {
        self.editor().viewport().into()
    }

    pub fn set_viewport(&self, viewport: ViewportState) {
        self.editor()
            .set_viewport((viewport.origin_x, viewport.origin_y), viewport.zoom);
    }

    pub fn set_view_size(&self, width: f64, height: f64) {
        self.editor().set_view_size(width, height);
    }

    pub fn zoom_in(&self) {
        self.editor().zoom_in();
    }

    pub fn zoom_out(&self) {
        self.editor().zoom_out();
    }

    pub fn reset_zoom(&self) {
        self.editor().reset_zoom();
    }

    pub fn zoom_to_fit(&self) {
        self.editor().zoom_to_fit();
    }

    pub fn reveal_content(&self) {
        self.editor().reveal_content();
    }

    pub fn tool(&self) -> Tool {
        self.editor().tool()
    }

    pub fn set_tool(&self, tool: Tool) {
        self.editor().set_tool(tool);
    }

    pub fn tool_lock(&self) -> bool {
        self.editor().tool_lock()
    }

    pub fn set_tool_lock(&self, locked: bool) {
        self.editor().set_tool_lock(locked);
    }

    pub fn set_dark_mode(&self, on: bool) {
        self.editor().set_dark_mode(on);
    }

    pub fn canvas_color(&self) -> u32 {
        self.editor().canvas_color()
    }

    pub fn pencil_only_drawing(&self) -> bool {
        self.editor().pencil_only_drawing()
    }

    pub fn set_pencil_only_drawing(&self, on: bool) {
        self.editor().set_pencil_only_drawing(on);
    }

    pub fn show_dimensions(&self) -> bool {
        self.editor().show_dimensions()
    }

    pub fn set_show_dimensions(&self, on: bool) {
        self.editor().set_show_dimensions(on);
    }

    pub fn unit(&self) -> f64 {
        self.editor().unit()
    }

    pub fn can_set_unit(&self) -> bool {
        self.editor().can_set_unit()
    }

    pub fn selection_measure(&self) -> Option<f64> {
        self.editor().selection_measure()
    }

    pub fn set_unit(&self, value: f64) -> bool {
        self.editor().set_unit(value)
    }

    pub fn reset_unit(&self) {
        self.editor().reset_unit();
    }

    /// A number, not a `u64`: JavaScript makes a `BigInt` of that. It has 53 bits, enough to
    /// count the changes of any Drawing.
    pub fn revision(&self) -> f64 {
        self.editor().revision() as f64
    }

    pub fn can_undo(&self) -> bool {
        self.editor().can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.editor().can_redo()
    }

    pub fn undo(&self) {
        self.editor().undo();
    }

    pub fn redo(&self) {
        self.editor().redo();
    }

    pub fn selection(&self) -> Vec<String> {
        self.editor().selection().to_vec()
    }

    pub fn properties(&self) -> Properties {
        self.editor().properties()
    }

    pub fn shows_properties(&self) -> bool {
        self.editor().shows_properties()
    }

    pub fn set_property(&self, property: Property) {
        self.editor().set_property(property);
    }

    pub fn text_editor(&self) -> Option<TextEditor> {
        self.editor().text_editor()
    }

    pub fn set_editing_text(&self, text: &str) {
        self.editor().set_editing_text(text);
    }

    pub fn commit_text(&self) {
        self.editor().commit_text();
    }

    pub fn edit_selected_text(&self) {
        self.editor().edit_selected_text();
    }

    pub fn cancel_text(&self) {
        self.editor().cancel_text();
    }

    pub fn duplicate(&self) {
        self.editor().duplicate();
    }

    pub fn copy_selection(&self) -> Option<String> {
        self.editor().copy_selection()
    }

    pub fn cut_selection(&self) -> Option<String> {
        self.editor().cut_selection()
    }

    pub fn paste(&self, text: &str) -> bool {
        self.editor().paste(text)
    }

    pub fn paste_at(&self, text: &str, x: f64, y: f64) -> bool {
        self.editor().paste_at(text, x, y)
    }

    pub fn insert_images(&self, images: Vec<ImageFile>) {
        self.editor().insert_images(images);
    }

    pub fn insert_images_at(&self, images: Vec<ImageFile>, x: f64, y: f64) {
        self.editor().insert_images_at(images, x, y);
    }

    pub fn delete_selection(&self) {
        self.editor().delete_selection();
    }

    pub fn group(&self) {
        self.editor().group();
    }

    pub fn ungroup(&self) {
        self.editor().ungroup();
    }

    pub fn select_all(&self) {
        self.editor().perform(penta_drawing::Command::SelectAll);
    }

    pub fn move_in_z_order(&self, how: ZOrder) {
        self.editor().move_in_z_order(how);
    }

    pub fn align(&self, how: Alignment) {
        self.editor().align(how);
    }

    pub fn distribute(&self, how: Distribution) {
        self.editor().distribute(how);
    }

    /// A number, as [`Editor::revision`].
    pub fn overlay_revision(&self) -> f64 {
        self.editor().overlay_revision() as f64
    }

    pub fn overlay(&self) -> Arc<Geometry> {
        Arc::new(Geometry {
            inner: self.editor().overlay(),
        })
    }

    pub fn dimensions(&self) -> Option<Dimensions> {
        self.editor().dimensions().map(|d| Dimensions {
            geometry: Arc::new(Geometry { inner: d.geometry }),
            labels: d.labels,
            color: d.color,
            opacity: d.opacity,
        })
    }

    /// The core's [`PointerEvent`], from its fields.
    #[allow(clippy::too_many_arguments)]
    pub fn pointer(
        &self,
        id: u32,
        phase: PointerPhase,
        x: f64,
        y: f64,
        kind: PointerKind,
        button: PointerButton,
        pressure: f32,
        timestamp: f64,
        modifier_bits: u8,
    ) {
        self.editor().pointer(PointerEvent {
            id: id.into(),
            phase,
            x,
            y,
            kind,
            button,
            pressure,
            timestamp,
            modifiers: modifiers(modifier_bits),
        });
    }

    pub fn scroll(&self, x: f64, y: f64, dx: f64, dy: f64, modifier_bits: u8) {
        self.editor().scroll(ScrollEvent {
            x,
            y,
            dx,
            dy,
            modifiers: modifiers(modifier_bits),
        });
    }

    pub fn magnify(&self, x: f64, y: f64, magnification: f64) {
        self.editor().magnify(MagnifyEvent {
            x,
            y,
            magnification,
        });
    }

    /// Performs the Command that [`penta_drawing::shortcuts`] binds to `key` with the keys held.
    pub fn press_key(&self, key: &str, modifier_bits: u8) -> bool {
        let held = modifiers(modifier_bits);
        let Some(shortcut) = penta_drawing::shortcuts()
            .into_iter()
            .find(|s| s.key == key && s.modifiers == held)
        else {
            return false;
        };
        self.editor().perform(shortcut.command);
        true
    }

    pub fn long_press(&self, x: f64, y: f64, kind: PointerKind) -> Option<ContextMenu> {
        self.editor().long_press(x, y, kind)
    }

    pub fn hover(&self, x: f64, y: f64, kind: PointerKind, modifier_bits: u8) {
        self.editor().hover(x, y, kind, modifiers(modifier_bits));
    }

    pub fn end_hover(&self) {
        self.editor().end_hover();
    }

    pub fn cursor(&self, x: f64, y: f64) -> Cursor {
        self.editor().cursor(x, y)
    }

    pub fn set_pan_key(&self, held: bool) {
        self.editor().set_pan_key(held);
    }

    pub fn file_bytes(&self, id: &str) -> Option<Vec<u8>> {
        self.editor().file_bytes(id)
    }

    pub fn selected_image(&self) -> Option<String> {
        self.editor().selected_image()
    }

    pub fn drawing_of(&self, scope: ExportScope) -> Option<Vec<u8>> {
        self.editor().drawing_of(scope)
    }

    pub fn export(&self, scope: ExportScope) -> Option<Export> {
        let export = self.editor().export(scope)?;
        Some(Export {
            geometry: Arc::new(Geometry {
                inner: export.geometry,
            }),
            x: export.x,
            y: export.y,
            width: export.width,
            height: export.height,
        })
    }

    pub fn geometry(&self) -> Arc<Geometry> {
        Arc::new(Geometry {
            inner: self.editor().geometry(),
        })
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

/// Zero-copy geometry (ADR-0007): the format is documented in [`penta_drawing::geometry`].
///
/// Only sizes and buffer addresses cross; the data stays where it is and the client reads it in
/// place from wasm memory. An address is valid exactly as long as the client holds this object,
/// and the buffers never change; but memory may grow in between, which replaces the
/// `ArrayBuffer` of every view of it, so clients make their views afresh after any call.
///
/// Addresses are `u32`: wasm memory is 32-bit, and a `u64` would be a `BigInt` in JavaScript.
pub struct Geometry {
    inner: penta_drawing::Geometry,
}

impl Geometry {
    /// A number, as [`Editor::revision`].
    pub fn generation(&self) -> f64 {
        self.inner.generation() as f64
    }

    pub fn part_count(&self) -> u32 {
        self.inner.parts().len() as u32
    }

    pub fn part_stride(&self) -> u32 {
        size_of::<penta_drawing::Part>() as u32
    }

    pub fn parts_address(&self) -> u32 {
        self.inner.parts().as_ptr() as u32
    }

    pub fn verb_count(&self) -> u32 {
        self.inner.verbs().len() as u32
    }

    pub fn verbs_address(&self) -> u32 {
        self.inner.verbs().as_ptr() as u32
    }

    pub fn coord_count(&self) -> u32 {
        self.inner.coords().len() as u32
    }

    pub fn coords_address(&self) -> u32 {
        self.inner.coords().as_ptr() as u32
    }

    pub fn text_line_count(&self) -> u32 {
        self.inner.text_lines().len() as u32
    }

    pub fn text_line_stride(&self) -> u32 {
        size_of::<penta_drawing::TextLine>() as u32
    }

    pub fn text_lines_address(&self) -> u32 {
        self.inner.text_lines().as_ptr() as u32
    }

    pub fn text_byte_count(&self) -> u32 {
        self.inner.text().len() as u32
    }

    pub fn text_address(&self) -> u32 {
        self.inner.text().as_ptr() as u32
    }

    pub fn image_count(&self) -> u32 {
        self.inner.images().len() as u32
    }

    pub fn image_stride(&self) -> u32 {
        size_of::<penta_drawing::Image>() as u32
    }

    pub fn images_address(&self) -> u32 {
        self.inner.images().as_ptr() as u32
    }

    pub fn file_id_byte_count(&self) -> u32 {
        self.inner.file_ids().len() as u32
    }

    pub fn file_ids_address(&self) -> u32 {
        self.inner.file_ids().as_ptr() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECTANGLE: &[u8] = br#"{"type":"excalidraw","elements":[
        {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40}]}"#;

    #[test]
    fn exported_counts_and_strides_describe_the_cores_buffers() {
        let editor = Editor::new();
        editor.load(RECTANGLE).unwrap();
        let geometry = editor.geometry();

        assert_eq!(geometry.part_count(), 1);
        assert_eq!(geometry.generation(), editor.geometry().generation());
        assert_eq!(geometry.part_stride(), 64);
        // Four edges, each drawn twice as a move and a cubic.
        assert_eq!(geometry.verb_count(), 16);
        assert_eq!(geometry.coord_count(), 8 * 2 + 8 * 6);
        assert_eq!(geometry.text_line_count(), 0);
        assert_eq!(geometry.image_count(), 0);
    }

    #[test]
    fn a_pointer_event_is_the_cores_with_the_keys_from_a_bit_set() {
        let editor = Editor::new();
        editor.load(RECTANGLE).unwrap();
        editor.set_view_size(200.0, 200.0);
        let event = |phase, x, y, bits| {
            editor.pointer(
                1,
                phase,
                x,
                y,
                PointerKind::Mouse,
                PointerButton::Primary,
                0.5,
                0.0,
                bits,
            )
        };
        // A click on the rectangle's edge selects it; the keys held decide nothing here, but
        // all four bits must make a `Modifiers`.
        event(PointerPhase::Down, 10.0, 30.0, 0);
        event(PointerPhase::Up, 10.0, 30.0, 0);
        assert_eq!(editor.selection(), ["a"]);
        assert_eq!(
            modifiers(0b1010),
            Modifiers {
                shift: false,
                ctrl: true,
                alt: false,
                meta: true
            }
        );
    }

    #[test]
    fn a_key_runs_the_command_bound_to_it_and_no_other() {
        let editor = Editor::new();
        assert!(editor.press_key("r", 0));
        assert_eq!(editor.tool(), Tool::Rectangle);
        assert!(!editor.press_key("no such key", 0));
    }
}
