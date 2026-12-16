//! The disc and glyphs of an icon made of two halves, which no single glyph of the font draws.

use super::{InlineIcon, PlacedGlyph, Run, ShapedSymbol, Text, TypeStyle, symbols};

impl Text {
    /// The two discs and glyphs of a two-part icon in a line of style `around`: the halves'
    /// discs overlap along the diagonal of the box, each smaller than the box so that its glyph
    /// and the cost text stay whole. Pushes the first half's run to `runs` and returns the
    /// second's, with the symbol.
    pub(super) fn shape_hybrid(
        &mut self,
        first: InlineIcon<'_>,
        second: InlineIcon<'_>,
        around: TypeStyle,
        run: u16,
        runs: &mut Vec<Run>,
    ) -> (ShapedSymbol, Run) {
        let em = around.size;
        let part = TypeStyle {
            size: em * symbols::HYBRID_SIZE,
            ..around
        };
        let (mut shaped, first_run) = self.shape_symbol(first, part, run);
        runs.push(first_run);
        let (other, second_run) = self.shape_symbol(second, part, run + 1);
        let shift = em * (1.0 - symbols::HYBRID_SIZE);
        shaped
            .glyphs
            .extend(other.glyphs.into_iter().map(|glyph| PlacedGlyph {
                x: glyph.x + shift,
                y: glyph.y + shift,
                ..glyph
            }));
        shaped.em = em;
        shaped.discs = vec![
            (0.0, symbols::HYBRID_SIZE, shaped.color),
            (shift / em, symbols::HYBRID_SIZE, other.color),
        ];
        (shaped, second_run)
    }
}
