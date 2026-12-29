//! The Drawing surface of the UniFFI library: the Editor, Geometry, input and
//! property value types and Drawing helpers. The logic lives in `penta-drawing`.

use std::sync::{Arc, Mutex, MutexGuard};

use penta_base::item_id::ItemId;
use penta_drawing::palette::{self, ColorKind, ColorName};
use penta_drawing::scene::{FillPattern, LineStyle};
use penta_drawing::{
    Alignment, Command, ContextMenu, Cursor, DimensionLabel, Distribution, Edges, ExportScope,
    Font, FontSize, ImageAttempt, ImageFile, ImageImport, MagnifyEvent, Modifiers, PencilDoubleTap,
    PointerButton, PointerEvent, PointerKind, PointerPhase, Properties, Property, ScrollEvent,
    Sections, Shortcut, Sloppiness, StrokeWidth, TextAlign, TextEditor, Tool, ZOrder,
};

use crate::{LoadError, Measurer, TextMeasurer};

/// Whether two Drawings are one Drawing: they share an Element, or both have
/// none. Bytes that are not a Drawing are no Drawing's.
#[uniffi::export]
pub fn are_same_drawing(a: Vec<u8>, b: Vec<u8>) -> bool {
    penta_drawing::are_same_drawing(&a, &b).unwrap_or(false)
}

/// The Item ID of the Drawing `bytes`, or `nil` if they hold none (or are no
/// Drawing).
#[uniffi::export]
pub fn drawing_item_id(bytes: Vec<u8>) -> Option<String> {
    penta_drawing::item_id::of(&bytes).map(|id| id.to_string())
}

/// The Drawing `bytes` with `item_id` as its Item ID, everything else as it
/// was. Fails if `bytes` are no Drawing or `item_id` is no Item ID.
#[uniffi::export]
pub fn drawing_with_item_id(bytes: Vec<u8>, item_id: String) -> Result<Vec<u8>, LoadError> {
    let invalid = |message: String| LoadError::Invalid { message };
    let id =
        ItemId::parse(&item_id).ok_or_else(|| invalid(format!("not an Item ID: {item_id}")))?;
    penta_drawing::item_id::with(&bytes, &id).map_err(|e| invalid(e.to_string()))
}

/// Whether `bytes` are a Drawing file; see [`penta_drawing::is_drawing`].
#[uniffi::export]
pub fn is_drawing(bytes: Vec<u8>) -> bool {
    penta_drawing::is_drawing(&bytes)
}

/// The Drawing found in an Image File; see [`penta_drawing::Embedded`].
#[derive(Debug, uniffi::Enum)]
pub enum EmbeddedDrawing {
    /// zlib-deflated `.excalidraw` document.
    Compressed { bytes: Vec<u8> },
    /// The `.excalidraw` document itself.
    Plain { bytes: Vec<u8> },
}

/// `png` with the deflated Drawing embedded, `nil` if `png` is no PNG; see
/// [`penta_drawing::embed_drawing`].
#[uniffi::export]
pub fn embed_drawing(png: Vec<u8>, deflated: Vec<u8>) -> Option<Vec<u8>> {
    penta_drawing::embed_drawing(&png, &deflated)
}

/// The Drawing embedded in `png`, `nil` if there is none; see
/// [`penta_drawing::extract_drawing`].
#[uniffi::export]
pub fn extract_drawing(png: Vec<u8>) -> Option<EmbeddedDrawing> {
    Some(match penta_drawing::extract_drawing(&png)? {
        penta_drawing::Embedded::Compressed(bytes) => EmbeddedDrawing::Compressed { bytes },
        penta_drawing::Embedded::Plain(bytes) => EmbeddedDrawing::Plain { bytes },
    })
}

/// What one exchange between a Drawing and its Disk File decided; see
/// [`penta_drawing::DiskExchange`].
#[derive(Debug, uniffi::Enum)]
pub enum DiskExchange {
    /// Write `app` and `disk` where they are present; keep `last_exchanged`
    /// for the next exchange.
    Exchanged {
        app: Option<Vec<u8>>,
        disk: Option<Vec<u8>>,
        last_exchanged: Vec<u8>,
    },
    /// The Disk File is gone: the tie ends.
    TieEnded,
    /// The Disk File is no Drawing: nothing is overwritten.
    NotADrawing,
}

/// Decides one exchange of the Drawing `app` with its Disk File `disk`
/// (`nil` if gone), given the bytes at the `last_exchanged`; see
/// [`penta_drawing::exchange_with_disk_file`].
#[uniffi::export]
pub fn exchange_with_disk_file(
    app: Vec<u8>,
    disk: Option<Vec<u8>>,
    last_exchanged: Option<Vec<u8>>,
) -> DiskExchange {
    match penta_drawing::exchange_with_disk_file(&app, disk.as_deref(), last_exchanged.as_deref()) {
        penta_drawing::DiskExchange::Exchanged {
            app,
            disk,
            last_exchanged,
        } => DiskExchange::Exchanged {
            app,
            disk,
            last_exchanged,
        },
        penta_drawing::DiskExchange::TieEnded => DiskExchange::TieEnded,
        penta_drawing::DiskExchange::NotADrawing => DiskExchange::NotADrawing,
    }
}

// Input events are plain data: UniFFI mirrors the core's definitions as
// records and enums, so there is exactly one definition of each.

#[uniffi::remote(Record)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

#[uniffi::remote(Enum)]
pub enum ExportScope {
    Scene,
    Selection,
}

/// An image export for the client to rasterise; see
/// [`penta_drawing::Export`].
#[derive(uniffi::Record)]
pub struct Export {
    pub geometry: Arc<Geometry>,
    /// The Scene rectangle the image shows, in Scene units.
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[uniffi::remote(Enum)]
pub enum PointerKind {
    Finger,
    Pencil,
    Mouse,
}

#[uniffi::remote(Enum)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

#[uniffi::remote(Enum)]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
}

#[uniffi::remote(Record)]
pub struct PointerEvent {
    pub id: u64,
    pub phase: PointerPhase,
    pub x: f64,
    pub y: f64,
    pub kind: PointerKind,
    pub button: PointerButton,
    pub pressure: f32,
    pub timestamp: f64,
    pub modifiers: Modifiers,
}

#[uniffi::remote(Record)]
pub struct ScrollEvent {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub modifiers: Modifiers,
}

#[uniffi::remote(Record)]
pub struct MagnifyEvent {
    pub x: f64,
    pub y: f64,
    pub magnification: f64,
}

#[uniffi::remote(Enum)]
pub enum Tool {
    Selection,
    Hand,
    Rectangle,
    Diamond,
    Ellipse,
    Line,
    Arrow,
    Freedraw,
    Eraser,
    Text,
}

#[uniffi::remote(Enum)]
pub enum Cursor {
    Arrow,
    Crosshair,
    Text,
    Move,
    Grab,
    Grabbing,
    Pointer,
    Eraser,
    ResizeNorthSouth,
    ResizeEastWest,
    ResizeNorthWestSouthEast,
    ResizeNorthEastSouthWest,
}

#[uniffi::remote(Enum)]
pub enum PencilDoubleTap {
    SwitchEraser,
    SwitchPrevious,
    Ignore,
}

#[uniffi::remote(Enum)]
pub enum ZOrder {
    Forward,
    Backward,
    ToFront,
    ToBack,
}

#[uniffi::remote(Enum)]
pub enum Alignment {
    Left,
    CenterHorizontally,
    Right,
    Top,
    CenterVertically,
    Bottom,
}

#[uniffi::remote(Enum)]
pub enum Distribution {
    Horizontally,
    Vertically,
}

// The properties panel's options and values; see
// [`penta_drawing::Property`].

#[uniffi::remote(Enum)]
pub enum FillPattern {
    Hachure,
    CrossHatch,
    Zigzag,
    Solid,
}

#[uniffi::remote(Enum)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
}

#[uniffi::remote(Enum)]
pub enum StrokeWidth {
    Thin,
    Medium,
    Bold,
}

#[uniffi::remote(Enum)]
pub enum Sloppiness {
    Architect,
    Artist,
    Cartoonist,
}

#[uniffi::remote(Enum)]
pub enum Edges {
    Sharp,
    Round,
}

#[uniffi::remote(Enum)]
pub enum FontSize {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

#[uniffi::remote(Enum)]
pub enum Font {
    HandDrawn,
    Normal,
    Code,
}

#[uniffi::remote(Enum)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[uniffi::remote(Enum)]
pub enum Property {
    StrokeColor(String),
    BackgroundColor(String),
    FillStyle(FillPattern),
    StrokeWidth(StrokeWidth),
    StrokeStyle(LineStyle),
    Sloppiness(Sloppiness),
    Edges(Edges),
    Opacity(f64),
    Font(Font),
    FontSize(FontSize),
    TextAlign(TextAlign),
}

#[uniffi::remote(Enum)]
pub enum Command {
    SetTool(Tool),
    ToggleToolLock,
    Undo,
    Redo,
    Duplicate,
    Delete,
    Group,
    Ungroup,
    MoveInZOrder(ZOrder),
    Align(Alignment),
    Distribute(Distribution),
    SelectAll,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    ZoomToFit,
    FinishLine,
    FinishLineOrEditText,
}

#[uniffi::remote(Record)]
pub struct Shortcut {
    pub key: String,
    pub modifiers: Modifiers,
    pub command: Command,
}

/// How Excalidraw shows a CSS colour in its dark theme, for swatches; see
/// [`penta_drawing::dark_mode_color`].
#[uniffi::export]
pub fn dark_mode_color(css: String) -> String {
    penta_drawing::dark_mode_color(&css)
}

/// Which property a colour is picked for.
#[uniffi::remote(Enum)]
pub enum ColorKind {
    Stroke,
    Background,
}

/// What to call a colour of the palette; see [`palette::ColorName`].
#[uniffi::remote(Record)]
pub struct ColorName {
    pub name: String,
    pub shade: Option<u8>,
}

/// The five colours offered without opening the picker.
#[uniffi::export]
pub fn palette_top_picks(kind: ColorKind) -> Vec<String> {
    palette::top_picks(kind)
}

/// The colour picker's grid, row by row (3 rows of 5).
#[uniffi::export]
pub fn palette_grid(kind: ColorKind) -> Vec<String> {
    palette::grid(kind)
}

/// The five shades of the hue a colour belongs to; none outside the palette.
#[uniffi::export]
pub fn palette_shades(color: String) -> Option<Vec<String>> {
    palette::shades(&color)
}

/// What to call a colour, in English; none outside the palette.
#[uniffi::export]
pub fn palette_color_name(color: String) -> Option<ColorName> {
    palette::name(&color)
}

/// The colour a typed hex code stands for; none if it is none.
#[uniffi::export]
pub fn color_from_hex(input: String) -> Option<String> {
    palette::from_hex(&input)
}

/// Every keyboard shortcut; see [`penta_drawing::shortcuts`].
#[uniffi::export]
pub fn shortcuts() -> Vec<Shortcut> {
    penta_drawing::shortcuts()
}

#[uniffi::remote(Record)]
pub struct Properties {
    pub stroke_color: Option<String>,
    pub background_color: Option<String>,
    pub fill_style: Option<FillPattern>,
    pub stroke_width: Option<StrokeWidth>,
    pub stroke_style: Option<LineStyle>,
    pub sloppiness: Option<Sloppiness>,
    pub edges: Option<Edges>,
    pub opacity: Option<f64>,
    pub font: Option<Font>,
    pub font_size: Option<FontSize>,
    pub text_align: Option<TextAlign>,
    pub sections: Sections,
}

#[uniffi::remote(Record)]
pub struct Sections {
    pub stroke_color: bool,
    pub background_color: bool,
    pub fill_style: bool,
    pub stroke_width: bool,
    pub stroke_style: bool,
    pub sloppiness: bool,
    pub edges: bool,
    pub opacity: bool,
    pub text: bool,
    pub align: bool,
    pub distribute: bool,
}

/// The text view to show over the Canvas while a text is edited, in view
/// coordinates; see [`penta_drawing::TextEditor`].
#[uniffi::remote(Record)]
pub struct TextEditor {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
    pub line_height: f64,
    pub font: Font,
    pub align: TextAlign,
    pub color: u32,
    pub opacity: f64,
    pub angle: f64,
    pub zoom: f64,
    pub fixed_width: bool,
}

/// Which menu a long-press opens; see [`penta_drawing::ContextMenu`].
#[uniffi::remote(Enum)]
pub enum ContextMenu {
    Element { can_group: bool, can_ungroup: bool },
    Canvas,
}

/// An image to paste or drop; see [`penta_drawing::ImageFile`].
#[uniffi::remote(Record)]
pub struct ImageFile {
    pub file_id: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// How to make the file of an image to insert; see [`penta_drawing::ImageImport`].
#[uniffi::remote(Enum)]
pub enum ImageImport {
    AsIs {
        mime_type: String,
    },
    /// The first of `attempts` that gives at most `max_size` bytes.
    Encoded {
        mime_type: String,
        attempts: Vec<ImageAttempt>,
        max_size: u64,
    },
}

/// One size (in pixels) and quality (0 to 1) to encode an image in.
#[uniffi::remote(Record)]
pub struct ImageAttempt {
    pub long_side: u32,
    pub quality: f64,
}

/// How to import the image of `width` x `height` pixels, as shown, whose file
/// has `size` bytes and starts with `header` (`picture_header_length` bytes);
/// see [`penta_drawing::import_image`].
#[uniffi::export]
pub fn import_image(
    header: Vec<u8>,
    size: u64,
    width: u32,
    height: u32,
    has_alpha: Option<bool>,
) -> ImageImport {
    penta_drawing::import_image(&header, size, (width, height), has_alpha)
}

/// What the Canvas shows; see [`penta_drawing::Viewport`]. Small and
/// cheap enough to read after every input event.
#[derive(uniffi::Record)]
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

/// Handle to the core's editor; see [`penta_drawing::Editor`].
///
/// UniFFI objects are shared, so the editor sits behind a lock; clients drive
/// it from one thread and never contend for it.
#[derive(uniffi::Object)]
pub struct Editor {
    inner: Mutex<penta_drawing::Editor>,
}

impl Editor {
    fn editor(&self) -> MutexGuard<'_, penta_drawing::Editor> {
        // A panic while holding the lock cannot leave the editor half-edited
        // in a way that matters more than carrying on does.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[uniffi::export]
impl Editor {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(penta_drawing::Editor::new()),
        }
    }

    /// Replaces the Scene with the Drawing in `bytes` (a `.excalidraw` file's
    /// content); see [`penta_drawing::Editor::load`].
    pub fn load(&self, bytes: Vec<u8>) -> Result<(), LoadError> {
        Ok(self.editor().load(&bytes)?)
    }

    /// The Scene as `.excalidraw` file content.
    pub fn save(&self) -> Vec<u8> {
        self.editor().save()
    }

    /// Merges `bytes`, the Drawing as Sync rewrote its file, into the open
    /// Scene without reloading; see
    /// [`penta_drawing::Editor::merge_synced`].
    pub fn merge_synced(&self, bytes: Vec<u8>) -> Result<(), LoadError> {
        self.editor()
            .merge_synced(&bytes)
            .map_err(|e| LoadError::Invalid {
                message: e.to_string(),
            })
    }

    /// Number of Elements shown in the Scene.
    pub fn element_count(&self) -> u64 {
        self.editor().element_count()
    }

    /// Hands the core the client's way to measure text; see
    /// [`penta_drawing::Editor::set_text_measurer`]. Call it before
    /// reading geometry that has labels in it.
    pub fn set_text_measurer(&self, measurer: Arc<dyn TextMeasurer>) {
        self.editor()
            .set_text_measurer(Arc::new(Measurer(measurer)));
    }

    /// The part of the Scene the Canvas shows. Read it after forwarding
    /// input; it never changes the geometry, which clients keep.
    pub fn viewport(&self) -> ViewportState {
        self.editor().viewport().into()
    }

    /// Shows the Scene from the given viewport, e.g. the one a Drawing was
    /// left at; see [`penta_drawing::Editor::set_viewport`]. Not a change
    /// of the Scene.
    pub fn set_viewport(&self, viewport: ViewportState) {
        self.editor()
            .set_viewport((viewport.origin_x, viewport.origin_y), viewport.zoom);
    }

    /// Reports the Canvas size in points; call on start and on every resize.
    pub fn set_view_size(&self, width: f64, height: f64) {
        self.editor().set_view_size(width, height);
    }

    /// One zoom step in around the middle of the view.
    pub fn zoom_in(&self) {
        self.editor().zoom_in();
    }

    /// One zoom step out around the middle of the view.
    pub fn zoom_out(&self) {
        self.editor().zoom_out();
    }

    /// Back to 100 % around the middle of the view.
    pub fn reset_zoom(&self) {
        self.editor().reset_zoom();
    }

    /// Frames all shown Elements.
    pub fn zoom_to_fit(&self) {
        self.editor().zoom_to_fit();
    }

    /// Frames all shown Elements if none is in view; once after opening.
    pub fn reveal_content(&self) {
        self.editor().reveal_content();
    }

    /// The active Tool.
    pub fn tool(&self) -> Tool {
        self.editor().tool()
    }

    pub fn set_tool(&self, tool: Tool) {
        self.editor().set_tool(tool);
    }

    /// The Pencil was double-tapped; `action` is what the user set for it in
    /// the system settings (anything that is not about Tools is `Ignore`).
    /// Read the Tool afterwards.
    pub fn pencil_double_tap(&self, action: PencilDoubleTap) {
        self.editor().pencil_double_tap(action);
    }

    /// Whether the Tool lock is on: the Tool stays after drawing a shape.
    pub fn tool_lock(&self) -> bool {
        self.editor().tool_lock()
    }

    /// Shows colours dark (the system appearance); see
    /// [`penta_drawing::Editor::set_dark_mode`]. It does not change
    /// `revision`: redraw after calling it.
    pub fn set_dark_mode(&self, on: bool) {
        self.editor().set_dark_mode(on);
    }

    /// Whether colours are shown dark.
    pub fn dark_mode(&self) -> bool {
        self.editor().dark_mode()
    }

    /// The colour of the Canvas as `0xRRGGBBAA`, as displayed; see
    /// [`penta_drawing::Editor::canvas_color`].
    pub fn canvas_color(&self) -> u32 {
        self.editor().canvas_color()
    }

    /// Turns the Tool lock on or off; turning it off returns to selection.
    pub fn set_tool_lock(&self, locked: bool) {
        self.editor().set_tool_lock(locked);
    }

    /// Whether Pencil-only drawing is on: the Pencil uses the current Tool
    /// while fingers only select, pan and zoom. It turns on by itself with
    /// the first Pencil input unless [`Editor::set_pencil_only_drawing`] was
    /// called, so read it after forwarding input and store it when it changes.
    pub fn pencil_only_drawing(&self) -> bool {
        self.editor().pencil_only_drawing()
    }

    /// The user's choice in settings, or the stored setting restored at
    /// launch (call it only if one is stored). Final: a Pencil no longer turns
    /// it on by itself afterwards.
    pub fn set_pencil_only_drawing(&self, on: bool) {
        self.editor().set_pencil_only_drawing(on);
    }

    /// Whether Dimensions are shown while resizing or drawing; off by default. The
    /// client stores it per Device.
    pub fn show_dimensions(&self) -> bool {
        self.editor().show_dimensions()
    }

    /// The user's choice in settings, or the stored setting restored at
    /// launch.
    pub fn set_show_dimensions(&self, on: bool) {
        self.editor().set_show_dimensions(on);
    }

    /// The Drawing's Unit: Scene pixels per unit of Dimensions, one until
    /// set. See [`penta_drawing::Editor::unit`].
    pub fn unit(&self) -> f64 {
        self.editor().unit()
    }

    /// Whether [`Editor::set_unit`] can measure: one Element or one group is
    /// selected.
    pub fn can_set_unit(&self) -> bool {
        self.editor().can_set_unit()
    }

    /// The selected Element's or group's width (a line's length) in units,
    /// to pre-fill the dialog; `None` unless [`Editor::can_set_unit`].
    pub fn selection_measure(&self) -> Option<f64> {
        self.editor().selection_measure()
    }

    /// Makes the Selection's measure read `value`; one undo step. `false`
    /// if `value` is not finite and above zero or nothing can be measured.
    pub fn set_unit(&self, value: f64) -> bool {
        self.editor().set_unit(value)
    }

    /// Makes the Unit one Scene pixel again; one undo step.
    pub fn reset_unit(&self) {
        self.editor().reset_unit();
    }

    /// Differs from before whenever the Scene changed; read it after
    /// forwarding input and ask for [`Editor::geometry`] again if it moved.
    pub fn revision(&self) -> u64 {
        self.editor().revision()
    }

    /// Whether there is something to undo; the undo button is enabled
    /// exactly then. Read it after forwarding input or a command.
    pub fn can_undo(&self) -> bool {
        self.editor().can_undo()
    }

    /// Whether there is something to redo; see [`Editor::can_undo`].
    pub fn can_redo(&self) -> bool {
        self.editor().can_redo()
    }

    /// Takes back the latest change to the Scene; see
    /// [`penta_drawing::Editor::undo`].
    pub fn undo(&self) {
        self.editor().undo();
    }

    /// Does again what was last undone.
    pub fn redo(&self) {
        self.editor().redo();
    }

    /// The ids of the selected Elements, in the order they were selected.
    pub fn selection(&self) -> Vec<String> {
        self.editor().selection().to_vec()
    }

    /// Whether grouping the Selection would do anything; the Element menu and
    /// the Canvas's accessibility custom actions offer Group exactly then.
    pub fn can_group(&self) -> bool {
        self.editor().can_group()
    }

    /// Whether ungrouping the Selection would do anything; see
    /// [`Editor::can_group`].
    pub fn can_ungroup(&self) -> bool {
        self.editor().can_ungroup()
    }

    /// What the properties panel shows; see
    /// [`penta_drawing::Editor::properties`]. Read it after forwarding
    /// input or a command.
    pub fn properties(&self) -> Properties {
        self.editor().properties()
    }

    /// Whether the properties panel is shown; see
    /// [`penta_drawing::Editor::shows_properties`]. Read it with
    /// [`Editor::properties`].
    pub fn shows_properties(&self) -> bool {
        self.editor().shows_properties()
    }

    /// Sets a property on the Selection and as the style of the next Element;
    /// see [`penta_drawing::Editor::set_property`].
    pub fn set_property(&self, property: Property) {
        self.editor().set_property(property);
    }

    /// The text view to show over the Canvas, `None` if no text is being
    /// edited; see [`penta_drawing::Editor::text_editor`]. Read it with
    /// the viewport after forwarding input or a command.
    pub fn text_editor(&self) -> Option<TextEditor> {
        self.editor().text_editor()
    }

    /// Tells the core what the text view says now; see
    /// [`penta_drawing::Editor::set_editing_text`].
    pub fn set_editing_text(&self, text: String) {
        self.editor().set_editing_text(&text);
    }

    /// Ends the editing of the text and keeps it; see
    /// [`penta_drawing::Editor::commit_text`].
    pub fn commit_text(&self) {
        self.editor().commit_text();
    }

    /// Opens the text view on the text of the Selection (Enter on a Mac):
    /// the label of a selected shape, which is made if it has none, or a
    /// selected text; see [`penta_drawing::Editor::edit_selected_text`].
    pub fn edit_selected_text(&self) {
        self.editor().edit_selected_text();
    }

    /// Ends the editing of the text and keeps it as it was; see
    /// [`penta_drawing::Editor::cancel_text`].
    pub fn cancel_text(&self) {
        self.editor().cancel_text();
    }

    /// Duplicates the Selection and selects the copies; see
    /// [`penta_drawing::Editor::duplicate`].
    pub fn duplicate(&self) {
        self.editor().duplicate();
    }

    /// The text to put on the clipboard for copying the Selection, `None`
    /// with nothing selected; see
    /// [`penta_drawing::Editor::copy_selection`].
    pub fn copy_selection(&self) -> Option<String> {
        self.editor().copy_selection()
    }

    /// Copies the Selection and deletes it; see
    /// [`penta_drawing::Editor::cut_selection`].
    pub fn cut_selection(&self) -> Option<String> {
        self.editor().cut_selection()
    }

    /// Pastes Excalidraw clipboard JSON in the middle of the view, returns
    /// whether `text` was one; see [`penta_drawing::Editor::paste`].
    pub fn paste(&self, text: String) -> bool {
        self.editor().paste(&text)
    }

    /// Pastes Excalidraw clipboard JSON around the point `(x, y)` of the
    /// view; see [`penta_drawing::Editor::paste_at`].
    pub fn paste_at(&self, text: String, x: f64, y: f64) -> bool {
        self.editor().paste_at(&text, x, y)
    }

    /// Puts pasted images in the middle of the view; see
    /// [`penta_drawing::Editor::insert_images`].
    pub fn insert_images(&self, images: Vec<ImageFile>) {
        self.editor().insert_images(images);
    }

    /// Puts dropped images around the point `(x, y)` of the view; see
    /// [`penta_drawing::Editor::insert_images_at`].
    pub fn insert_images_at(&self, images: Vec<ImageFile>, x: f64, y: f64) {
        self.editor().insert_images_at(images, x, y);
    }

    /// Deletes the Selection; see
    /// [`penta_drawing::Editor::delete_selection`].
    pub fn delete_selection(&self) {
        self.editor().delete_selection();
    }

    /// Groups the Selection; see [`penta_drawing::Editor::group`].
    pub fn group(&self) {
        self.editor().group();
    }

    /// Dissolves the groups that are selected; see
    /// [`penta_drawing::Editor::ungroup`].
    pub fn ungroup(&self) {
        self.editor().ungroup();
    }

    /// Carries out `command`; see [`penta_drawing::Editor::perform`].
    pub fn perform(&self, command: Command) {
        self.editor().perform(command);
    }

    /// Moves the Selection in z-order; see
    /// [`penta_drawing::Editor::move_in_z_order`].
    pub fn move_in_z_order(&self, how: ZOrder) {
        self.editor().move_in_z_order(how);
    }

    /// Lines up the Selection; see [`penta_drawing::Editor::align`].
    pub fn align(&self, how: Alignment) {
        self.editor().align(how);
    }

    /// Spaces the Selection evenly; see [`penta_drawing::Editor::distribute`].
    pub fn distribute(&self, how: Distribution) {
        self.editor().distribute(how);
    }

    /// Differs from before whenever [`Editor::overlay`] may: read it after
    /// forwarding input and ask for the overlay again if it moved.
    pub fn overlay_revision(&self) -> u64 {
        self.editor().overlay_revision()
    }

    /// The selection frames to draw over the Scene, in Scene coordinates and
    /// for the current zoom; see [`penta_drawing::Editor::overlay`].
    pub fn overlay(&self) -> Arc<Geometry> {
        Arc::new(Geometry {
            inner: self.editor().overlay(),
        })
    }

    /// The Dimensions of the resize or drawing in progress, if shown; ask again when
    /// [`Editor::overlay_revision`] moves. See
    /// [`penta_drawing::Editor::dimensions`].
    pub fn dimensions(&self) -> Option<Dimensions> {
        self.editor().dimensions().map(|d| Dimensions {
            geometry: Arc::new(Geometry { inner: d.geometry }),
            labels: d.labels,
            color: d.color,
            opacity: d.opacity,
        })
    }

    /// A step of a finger, Pencil or mouse; see
    /// [`penta_drawing::Editor::pointer`].
    pub fn pointer(&self, event: PointerEvent) {
        self.editor().pointer(event);
    }

    /// A finger or mouse held at a view point; see
    /// [`penta_drawing::Editor::long_press`]. `None` if the press
    /// means nothing.
    pub fn long_press(&self, x: f64, y: f64, kind: PointerKind) -> Option<ContextMenu> {
        self.editor().long_press(x, y, kind)
    }

    /// A mouse or Pencil hovers at a view point; see
    /// [`penta_drawing::Editor::hover`].
    pub fn hover(&self, x: f64, y: f64, kind: PointerKind, modifiers: Modifiers) {
        self.editor().hover(x, y, kind, modifiers);
    }

    /// Nothing hovers over the Canvas any more.
    pub fn end_hover(&self) {
        self.editor().end_hover();
    }

    /// The mouse cursor at the view point `(x, y)`; see
    /// [`penta_drawing::Editor::cursor`].
    pub fn cursor(&self, x: f64, y: f64) -> Cursor {
        self.editor().cursor(x, y)
    }

    /// The space bar went down (`true`) or up; see
    /// [`penta_drawing::Editor::set_pan_key`].
    pub fn set_pan_key(&self, held: bool) {
        self.editor().set_pan_key(held);
    }

    /// A scroll wheel or trackpad scroll (Mac).
    pub fn scroll(&self, event: ScrollEvent) {
        self.editor().scroll(event);
    }

    /// A trackpad pinch (Mac).
    pub fn magnify(&self, event: MagnifyEvent) {
        self.editor().magnify(event);
    }

    /// The bytes of the image file `id` as stored in the Drawing, for the
    /// client to decode; `None` if the Drawing has no such file. Read it
    /// when [`Geometry`] names a file the client has no texture for yet.
    pub fn file_bytes(&self, id: String) -> Option<Vec<u8>> {
        self.editor().file_bytes(&id)
    }

    /// The id of the image file of the Selection if it is exactly one image;
    /// see [`penta_drawing::Editor::selected_image`].
    pub fn selected_image(&self) -> Option<String> {
        self.editor().selected_image()
    }

    /// The `.excalidraw` document of `scope`, `None` if the Selection is
    /// empty; see [`penta_drawing::Editor::drawing_of`].
    pub fn drawing_of(&self, scope: ExportScope) -> Option<Vec<u8>> {
        self.editor().drawing_of(scope)
    }

    /// What a PNG export of `scope` shows, `None` if nothing; see
    /// [`penta_drawing::Editor::export`].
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

    /// The paths to draw for the Scene; see [`penta_drawing::Editor::geometry`].
    pub fn geometry(&self) -> Arc<Geometry> {
        Arc::new(Geometry {
            inner: self.editor().geometry(),
        })
    }
}

/// Dimensions to draw over the overlay: lines and ticks as geometry, and the
/// labels for the client to draw in the system font.
#[derive(uniffi::Record)]
pub struct Dimensions {
    pub geometry: Arc<Geometry>,
    pub labels: Vec<DimensionLabel>,
    /// The colour of lines and labels, `0xRRGGBBAA`, drawn at `opacity`.
    pub color: u32,
    pub opacity: f32,
}

/// One number of the Dimensions: its text, the Scene point it is centred on
/// and its angle (clockwise, radians).
#[uniffi::remote(Record)]
pub struct DimensionLabel {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

/// Zero-copy geometry (ADR-0007): the format is documented in
/// [`penta_drawing::geometry`].
///
/// Only sizes and buffer addresses cross UniFFI; the data itself stays where
/// it is and the client reads it in place. An address is valid exactly as long
/// as the client holds this object, and the buffers never change.
#[derive(uniffi::Object)]
pub struct Geometry {
    inner: penta_drawing::Geometry,
}

#[uniffi::export]
impl Geometry {
    /// Tells whether cached per-Element results are still valid; see
    /// [`penta_drawing::Geometry::generation`].
    pub fn generation(&self) -> u64 {
        self.inner.generation()
    }

    /// Number of [`penta_drawing::Part`] records at `parts_address`.
    pub fn part_count(&self) -> u64 {
        self.inner.parts().len() as u64
    }

    /// Size in bytes of one part record, so clients can check that their
    /// mirror of the record has the same layout.
    pub fn part_stride(&self) -> u64 {
        size_of::<penta_drawing::Part>() as u64
    }

    pub fn parts_address(&self) -> u64 {
        self.inner.parts().as_ptr() as u64
    }

    /// Number of bytes (one verb each) at `verbs_address`.
    pub fn verb_count(&self) -> u64 {
        self.inner.verbs().len() as u64
    }

    pub fn verbs_address(&self) -> u64 {
        self.inner.verbs().as_ptr() as u64
    }

    /// Number of `f32` operands at `coords_address`.
    pub fn coord_count(&self) -> u64 {
        self.inner.coords().len() as u64
    }

    pub fn coords_address(&self) -> u64 {
        self.inner.coords().as_ptr() as u64
    }

    /// Number of [`penta_drawing::TextLine`] records at
    /// `text_lines_address`.
    pub fn text_line_count(&self) -> u64 {
        self.inner.text_lines().len() as u64
    }

    /// Size in bytes of one text line record; see `part_stride`.
    pub fn text_line_stride(&self) -> u64 {
        size_of::<penta_drawing::TextLine>() as u64
    }

    pub fn text_lines_address(&self) -> u64 {
        self.inner.text_lines().as_ptr() as u64
    }

    /// Number of bytes (UTF-8) at `text_address`.
    pub fn text_byte_count(&self) -> u64 {
        self.inner.text().len() as u64
    }

    pub fn text_address(&self) -> u64 {
        self.inner.text().as_ptr() as u64
    }

    /// Number of [`penta_drawing::Image`] records at `images_address`.
    pub fn image_count(&self) -> u64 {
        self.inner.images().len() as u64
    }

    /// Size in bytes of one image record; see `part_stride`.
    pub fn image_stride(&self) -> u64 {
        size_of::<penta_drawing::Image>() as u64
    }

    pub fn images_address(&self) -> u64 {
        self.inner.images().as_ptr() as u64
    }

    /// Number of bytes (UTF-8) at `file_ids_address`.
    pub fn file_id_byte_count(&self) -> u64 {
        self.inner.file_ids().len() as u64
    }

    pub fn file_ids_address(&self) -> u64 {
        self.inner.file_ids().as_ptr() as u64
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawing_of_a_scope_goes_into_a_png_and_comes_out() {
        let editor = Editor::new();
        let drawing = editor.drawing_of(ExportScope::Scene).unwrap();
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        // IEND with its CRC.
        png.extend_from_slice(b"\0\0\0\0IEND\xaeB`\x82");

        let image_file = embed_drawing(png, drawing.clone()).unwrap();

        assert!(matches!(
            extract_drawing(image_file),
            Some(EmbeddedDrawing::Compressed { bytes }) if bytes == drawing
        ));
        assert!(embed_drawing(b"no png".to_vec(), drawing).is_none());
    }

    #[test]
    fn exported_addresses_point_at_the_cores_buffers_without_copying() {
        let editor = Editor::new();
        editor
            .load(
                br#"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40}]}"#
                    .to_vec(),
            )
            .unwrap();
        let geometry = editor.geometry();

        assert_eq!(geometry.part_count(), 1);
        assert_eq!(geometry.generation(), editor.geometry().generation());
        assert_eq!(geometry.part_stride(), 64);
        // Four edges, each drawn twice as a move and a cubic.
        assert_eq!(geometry.verb_count(), 16);
        assert_eq!(geometry.coord_count(), 8 * 2 + 8 * 6);
        // SAFETY: the addresses come from `geometry`, which is alive and
        // whose buffers hold at least the counts reported above.
        unsafe {
            let parts = geometry.parts_address() as *const penta_drawing::Part;
            assert_eq!((*parts).width, 2.0);
            let verbs = geometry.verbs_address() as *const u8;
            assert_eq!(*verbs, penta_drawing::Verb::Move as u8);
            let coords = geometry.coords_address() as *const f32;
            assert_eq!(*coords, 10.0);
        }
    }

    /// Half a font size per character.
    struct Monospace;

    impl TextMeasurer for Monospace {
        fn line_width(&self, text: String, _: Font, font_size: f64) -> f64 {
            text.chars().count() as f64 * font_size / 2.0
        }
    }

    #[test]
    fn text_lines_are_exposed_as_buffers_and_labels_wrap_with_the_clients_measurer() {
        let editor = Editor::new();
        editor.set_text_measurer(Arc::new(Monospace));
        editor
            .load(
                br#"{"type":"excalidraw","elements":[
                {"id":"b","type":"rectangle","x":0,"y":0,"width":100,"height":100,
                 "boundElements":[{"type":"text","id":"t"}]},
                {"id":"t","type":"text","containerId":"b","fontSize":20,"text":"ab cd ef",
                 "originalText":"aaaa bbbb cccc","width":10,"height":25}]}"#
                    .to_vec(),
            )
            .unwrap();
        let geometry = editor.geometry();

        assert_eq!(geometry.text_line_count(), 2);
        assert_eq!(geometry.text_line_stride(), 52);
        assert_eq!(geometry.text_byte_count(), "aaaa bbbbcccc".len() as u64);
        // SAFETY: the addresses come from `geometry`, which is alive and
        // whose buffers hold at least the counts reported above.
        unsafe {
            let lines = geometry.text_lines_address() as *const penta_drawing::TextLine;
            let second = *lines.add(1);
            let text = std::slice::from_raw_parts(
                (geometry.text_address() as *const u8).add(second.text_start as usize),
                second.text_len as usize,
            );
            assert_eq!(text, b"cccc");
            assert_eq!(second.font_size, 20.0);
        }
    }

    #[test]
    fn images_and_their_files_are_exposed_without_the_core_decoding_anything() {
        let editor = Editor::new();
        editor
            .load(
                br#"{"type":"excalidraw","elements":[
                {"id":"i","type":"image","x":1,"y":2,"width":30,"height":40,"fileId":"f1"}],
                "files":{"f1":{"dataURL":"data:image/png;base64,aGVsbG8="}}}"#
                    .to_vec(),
            )
            .unwrap();
        let geometry = editor.geometry();

        assert_eq!(geometry.image_count(), 1);
        assert_eq!(geometry.image_stride(), 84);
        assert_eq!(geometry.file_id_byte_count(), 2);
        // SAFETY: the addresses come from `geometry`, which is alive and
        // whose buffers hold at least the counts reported above.
        unsafe {
            let image = *(geometry.images_address() as *const penta_drawing::Image);
            assert_eq!((image.x, image.width), (1.0, 30.0));
            let id = std::slice::from_raw_parts(
                (geometry.file_ids_address() as *const u8).add(image.file_id_start as usize),
                image.file_id_len as usize,
            );
            assert_eq!(id, b"f1");
        }
        assert_eq!(editor.file_bytes("f1".into()), Some(b"hello".to_vec()));
        assert_eq!(editor.file_bytes("other".into()), None);
    }

    #[test]
    fn properties_are_set_and_read_through_the_bindings() {
        let editor = Editor::new();
        assert_eq!(editor.properties().stroke_width, Some(StrokeWidth::Medium));
        editor.set_property(Property::StrokeWidth(StrokeWidth::Bold));
        editor.set_property(Property::StrokeColor("#e03131".into()));
        let shown = editor.properties();
        assert_eq!(shown.stroke_width, Some(StrokeWidth::Bold));
        assert_eq!(shown.stroke_color.as_deref(), Some("#e03131"));
    }

    #[test]
    fn a_text_is_created_through_the_text_editor() {
        let editor = Editor::new();
        editor.set_text_measurer(Arc::new(Monospace));
        editor.set_property(Property::FontSize(FontSize::Large));
        editor.set_tool(Tool::Text);
        for phase in [PointerPhase::Down, PointerPhase::Up] {
            editor.pointer(PointerEvent {
                id: 1,
                phase,
                x: 100.0,
                y: 200.0,
                kind: PointerKind::Finger,
                button: PointerButton::Primary,
                pressure: 0.5,
                timestamp: 1.0,
                modifiers: Modifiers {
                    shift: false,
                    ctrl: false,
                    alt: false,
                    meta: false,
                },
            });
        }
        // A line of 28 points is 35 high; the first is centred on the tap.
        let open = editor.text_editor().expect("a text editor is open");
        assert_eq!((open.x, open.y, open.font_size), (100.0, 182.5, 28.0));
        assert_eq!(open.align, TextAlign::Left);

        editor.set_editing_text("Hi".into());
        assert_eq!(editor.text_editor().map(|e| e.width), Some(28.0));
        editor.commit_text();

        assert!(editor.text_editor().is_none());
        assert_eq!(editor.element_count(), 1);
        assert_eq!(editor.properties().font_size, Some(FontSize::Large));
    }

    #[test]
    fn input_events_move_the_viewport_reported_back() {
        let editor = Editor::new();
        editor.scroll(ScrollEvent {
            x: 0.0,
            y: 0.0,
            dx: 10.0,
            dy: 20.0,
            modifiers: Modifiers::default(),
        });

        let viewport = editor.viewport();
        assert_eq!((viewport.origin_x, viewport.origin_y), (-10.0, -20.0));
        assert_eq!(viewport.zoom, 1.0);
    }

    #[test]
    fn a_viewport_set_is_the_viewport_reported_back() {
        let editor = Editor::new();
        let revision = editor.revision();

        editor.set_viewport(ViewportState {
            origin_x: 30.0,
            origin_y: -12.5,
            zoom: 2.0,
        });

        let viewport = editor.viewport();
        assert_eq!((viewport.origin_x, viewport.origin_y), (30.0, -12.5));
        assert_eq!(viewport.zoom, 2.0);
        assert_eq!(editor.revision(), revision);
    }

    #[test]
    fn zoom_commands_and_the_hand_tool_work_through_the_bindings() {
        let editor = Editor::new();
        editor.set_view_size(400.0, 200.0);
        editor.zoom_in();
        assert!((editor.viewport().zoom - 1.1).abs() < 1e-9);
        editor.reset_zoom();
        assert_eq!(editor.viewport().zoom, 1.0);

        editor.set_tool(Tool::Hand);
        assert_eq!(editor.tool(), Tool::Hand);
        let touch = |phase, x| PointerEvent {
            id: 1,
            phase,
            x,
            y: 0.0,
            kind: PointerKind::Finger,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers::default(),
        };
        editor.pointer(touch(PointerPhase::Down, 10.0));
        editor.pointer(touch(PointerPhase::Move, 30.0));
        assert_eq!(editor.viewport().origin_x, -20.0);
    }

    #[test]
    fn dragging_with_a_shape_tool_draws_a_shape_and_returns_to_selection() {
        let editor = Editor::new();
        let revision = editor.revision();
        editor.set_tool(Tool::Rectangle);
        let mouse = |phase, x, y| PointerEvent {
            id: 0,
            phase,
            x,
            y,
            kind: PointerKind::Mouse,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers::default(),
        };
        editor.pointer(mouse(PointerPhase::Down, 10.0, 10.0));
        editor.pointer(mouse(PointerPhase::Move, 60.0, 40.0));
        editor.pointer(mouse(PointerPhase::Up, 60.0, 40.0));

        assert_ne!(editor.revision(), revision);
        assert_eq!(editor.element_count(), 1);
        assert_eq!(editor.tool(), Tool::Selection);
        assert!(!editor.tool_lock());
        editor.set_tool(Tool::Ellipse);
        editor.set_tool_lock(true);
        assert!(editor.tool_lock());
    }

    #[test]
    fn tapping_an_element_selects_it_and_the_overlay_frames_it() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();
        assert_eq!(editor.overlay().part_count(), 0);
        let revision = editor.overlay_revision();

        let mouse = |phase| PointerEvent {
            id: 0,
            phase,
            x: 20.0,
            y: 30.0,
            kind: PointerKind::Mouse,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers::default(),
        };
        editor.pointer(mouse(PointerPhase::Down));
        editor.pointer(mouse(PointerPhase::Up));

        assert_eq!(editor.selection(), ["a"]);
        assert_ne!(editor.overlay_revision(), revision);
        // The frame and the handles of the Selection: the box 10..40 by
        // 20..60 is too small for the handles on its sides, so four corners
        // and the rotation handle are drawn, each a fill and a stroke.
        assert_eq!(editor.overlay().part_count(), 1 + 5 * 2);
    }

    #[test]
    fn dimensions_show_while_a_resize_runs_with_the_setting_on() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();
        assert!(!editor.show_dimensions());
        editor.set_show_dimensions(true);
        let mouse = |phase, (x, y)| PointerEvent {
            id: 0,
            phase,
            x,
            y,
            kind: PointerKind::Mouse,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers::default(),
        };
        editor.pointer(mouse(PointerPhase::Down, (20.0, 30.0)));
        editor.pointer(mouse(PointerPhase::Up, (20.0, 30.0)));
        assert!(editor.dimensions().is_none());

        // The south-east handle is 6 beyond the corner (40, 60); the pointer
        // keeps its distance, so the corner ends at (60, 70).
        editor.pointer(mouse(PointerPhase::Down, (44.0, 64.0)));
        editor.pointer(mouse(PointerPhase::Move, (54.0, 69.0)));
        editor.pointer(mouse(PointerPhase::Move, (64.0, 74.0)));

        let dimensions = editor.dimensions().expect("shown while resizing");
        let texts: Vec<_> = dimensions.labels.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["50.00", "50.00"]);
        assert_eq!(dimensions.geometry.part_count(), 1);

        editor.pointer(mouse(PointerPhase::Up, (64.0, 74.0)));
        assert!(editor.dimensions().is_none());
    }

    #[test]
    fn the_unit_is_set_and_reset_through_the_bindings() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();
        assert!(!editor.can_set_unit());
        for phase in [PointerPhase::Down, PointerPhase::Up] {
            editor.pointer(PointerEvent {
                id: 0,
                phase,
                x: 20.0,
                y: 30.0,
                kind: PointerKind::Mouse,
                button: PointerButton::Primary,
                pressure: 0.5,
                timestamp: 0.0,
                modifiers: Modifiers::default(),
            });
        }
        assert_eq!(editor.selection_measure(), Some(30.0));

        assert!(!editor.set_unit(0.0));
        assert!(editor.set_unit(3.0));
        assert_eq!(editor.unit(), 10.0);
        editor.reset_unit();
        assert_eq!(editor.unit(), 1.0);
    }

    #[test]
    fn the_selection_commands_work_through_the_bindings() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();
        let mouse = |phase| PointerEvent {
            id: 0,
            phase,
            x: 20.0,
            y: 30.0,
            kind: PointerKind::Mouse,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers::default(),
        };
        editor.pointer(mouse(PointerPhase::Down));
        editor.pointer(mouse(PointerPhase::Up));
        assert_eq!(editor.selection(), ["a"]);

        editor.duplicate();
        assert_eq!(editor.element_count(), 2);
        editor.move_in_z_order(ZOrder::ToBack);
        assert!(editor.can_undo());
        editor.delete_selection();
        assert_eq!(editor.element_count(), 1);
        assert!(editor.selection().is_empty());
    }

    #[test]
    fn a_long_press_passes_through_the_bindings() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();

        assert_eq!(
            editor.long_press(20.0, 30.0, PointerKind::Finger),
            Some(ContextMenu::Element {
                can_group: false,
                can_ungroup: false
            })
        );
        assert_eq!(editor.selection(), ["a"]);
        assert_eq!(
            editor.long_press(300.0, 300.0, PointerKind::Finger),
            Some(ContextMenu::Canvas)
        );
        assert_eq!(editor.long_press(20.0, 30.0, PointerKind::Pencil), None);
    }

    #[test]
    fn grouping_works_through_the_bindings() {
        let editor = Editor::new();
        editor
            .load(
                br##"{"type":"excalidraw","elements":[
                    {"id":"a","type":"rectangle","x":0,"y":0,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"},
                    {"id":"b","type":"rectangle","x":100,"y":0,"width":30,"height":40,
                     "backgroundColor":"#ffc9c9"}]}"##
                    .to_vec(),
            )
            .unwrap();
        let mouse = |phase, x, shift| PointerEvent {
            id: 0,
            phase,
            x,
            y: 20.0,
            kind: PointerKind::Mouse,
            button: PointerButton::Primary,
            pressure: 0.5,
            timestamp: 0.0,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
        };
        for (x, shift) in [(15.0, false), (115.0, true)] {
            editor.pointer(mouse(PointerPhase::Down, x, shift));
            editor.pointer(mouse(PointerPhase::Up, x, shift));
        }
        assert_eq!(
            editor.long_press(15.0, 20.0, PointerKind::Mouse),
            Some(ContextMenu::Element {
                can_group: true,
                can_ungroup: false
            })
        );

        editor.group();
        assert_eq!(
            editor.long_press(15.0, 20.0, PointerKind::Mouse),
            Some(ContextMenu::Element {
                can_group: false,
                can_ungroup: true
            })
        );

        editor.ungroup();
        assert_eq!(
            editor.long_press(15.0, 20.0, PointerKind::Mouse),
            Some(ContextMenu::Element {
                can_group: true,
                can_ungroup: false
            })
        );
    }

    #[test]
    fn load_errors_carry_the_cores_message() {
        let error = Editor::new().load(b"[]".to_vec()).unwrap_err();

        assert!(error.to_string().contains("not an Excalidraw Drawing"));
    }

    #[test]
    fn loaded_bytes_are_saved_back() {
        let editor = Editor::new();
        let bytes = Editor::new().save();
        editor.load(bytes.clone()).unwrap();

        assert_eq!(editor.save(), bytes);
    }
}
