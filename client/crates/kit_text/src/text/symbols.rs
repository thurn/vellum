//! Named inline icons in text. The caller chooses the font, glyph and colors.

use std::ops::Range;

use std::borrow::Cow;

use kit_base::atlas::IconId;
use kit_base::typography::fonts::Font;
use parley::{Layout, PositionedLayoutItem};
use read_fonts::types::GlyphId;
use read_fonts::{FontRef, TableProvider};

/// The character parley lays out an inline box at.
pub const OBJECT: char = '\u{fffc}';

/// An inline icon's glyph size relative to its one-em box.
pub const GLYPH_SIZE: f32 = 0.8;

/// The size of each disc of a hybrid symbol relative to its one-em box.
pub const HYBRID_SIZE: f32 = 0.6;

/// How far an inline box hangs below the baseline, in ems, in a font with no cap height.
pub const DROP: f32 = 0.1;

/// The byte ranges of the names delimited by braces, including the braces.
#[must_use]
pub fn tokens(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find('{').map(|at| from + at) {
        match text[open + 1..].find('}') {
            Some(0) => from = open + 1,
            Some(length) => {
                let end = open + 1 + length + 1;
                found.push(open..end);
                from = end;
            }
            None => break,
        }
    }
    found
}

/// The glyph and colors of an inline icon.
pub struct InlineIcon<'a> {
    /// Glyph text and its font. With no font, it uses the font of the surrounding text.
    pub glyph: (Cow<'a, str>, Option<Font>),
    pub background: [u8; 4],
    pub ink: [u8; 4],
    /// The second half of a hybrid symbol, drawn in a disc of its own beside this one.
    pub other: Option<Box<InlineIcon<'a>>>,
    /// An icon of the atlas drawn in the color of the text around it, in place of the disc and
    /// the glyph.
    pub art: Option<IconId>,
}

/// Resolves an inline name as an icon. A text shaper without a resolver reads braces literally.
pub type IconResolver = fn(&str) -> InlineIcon<'_>;

/// The height of a capital letter in the font file `data`, in ems (`OS/2` `sCapHeight`), or
/// `None` if the file does not say.
#[must_use]
pub fn cap_height(data: &[u8]) -> Option<f32> {
    let font = FontRef::new(data).ok()?;
    let cap = font.os2().ok()?.s_cap_height()?;
    let em = font.head().ok()?.units_per_em();
    (cap > 0 && em > 0).then(|| f32::from(cap) / f32::from(em))
}

/// The box around the ink of glyph `glyph` of face `index` of the font file `data`, in ems
/// with y up from the baseline, as `[left, bottom, right, top]`: the outline's own bounds in
/// its `glyf` entry. `None` for a glyph with no outline or a font without a `glyf` table.
#[must_use]
pub fn ink(data: &[u8], index: u32, glyph: u16) -> Option<[f32; 4]> {
    let font = FontRef::from_index(data, index).ok()?;
    let em = f32::from(font.head().ok()?.units_per_em());
    let outline = font
        .loca(None)
        .ok()?
        .get_glyf(GlyphId::new(u32::from(glyph)), &font.glyf().ok()?)
        .ok()??;
    let units = [
        outline.x_min(),
        outline.y_min(),
        outline.x_max(),
        outline.y_max(),
    ];
    Some(units.map(|unit| f32::from(unit) / em))
}

/// The box around the ink of every glyph of `layout`, in its coordinates (y down), as
/// `[left, top, right, bottom]`, or `None` if no glyph has an outline it can read.
pub(super) fn layout_ink(layout: &Layout<u16>) -> Option<[f32; 4]> {
    let mut found: Option<[f32; 4]> = None;
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(run) = item else {
                continue;
            };
            let font = run.run().font();
            let size = run.run().font_size();
            for glyph in run.positioned_glyphs() {
                let Some([left, bottom, right, top]) = u16::try_from(glyph.id)
                    .ok()
                    .and_then(|id| ink(font.data.as_ref(), font.index, id))
                else {
                    continue;
                };
                let rect = [
                    glyph.x + left * size,
                    glyph.y - top * size,
                    glyph.x + right * size,
                    glyph.y - bottom * size,
                ];
                found = Some(found.map_or(rect, |was| {
                    [
                        was[0].min(rect[0]),
                        was[1].min(rect[1]),
                        was[2].max(rect[2]),
                        was[3].max(rect[3]),
                    ]
                }));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::tokens;

    #[test]
    fn names_are_found_between_nonempty_braces() {
        assert_eq!(tokens("Go {left}{up}"), vec![3..9, 9..13]);
        assert_eq!(tokens("{} and {up}"), vec![7..11]);
        assert!(tokens("open {up").is_empty());
    }
}
