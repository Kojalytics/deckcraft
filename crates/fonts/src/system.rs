//! Glyphs only the system can draw: iOS keeps the pictures of "Apple Color Emoji" in a format of
//! its own (`emjc`), so there the app draws them with the system's text drawing.

use std::sync::OnceLock;

/// A drawn glyph.
#[derive(Clone, Debug)]
pub struct GlyphPicture {
    pub width: u32,
    pub height: u32,
    /// Premultiplied BGRA rows, packed.
    pub bgra: Vec<u8>,
    /// Where it goes: font units from the pen, y down.
    pub rect: kurbo::Rect,
}

/// Draws glyph `gid` of the system's emoji font at `ppem` pixels per em.
pub type SystemGlyphs = fn(gid: u32, ppem: f32) -> Option<GlyphPicture>;

static SYSTEM_GLYPHS: OnceLock<SystemGlyphs> = OnceLock::new();

/// Sets who draws "Apple Color Emoji" where the system keeps its format to itself. The first call
/// counts.
pub fn set_system_glyphs(draw: SystemGlyphs) {
    let _ = SYSTEM_GLYPHS.set(draw);
}

/// Glyph `gid` of `face` as the system draws it; `None` for any other font than its emoji.
pub fn system_glyph(face: &crate::FontFace, gid: u32, ppem: f32) -> Option<GlyphPicture> {
    let draw = SYSTEM_GLYPHS.get().filter(|_| face.family == "Apple Color Emoji")?;
    draw(gid, ppem)
}
