//! A badge with an icon and, beside it, a number: the exhaust tile and the party badge.

use game_art::badges::Label;
use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::{FrameBuilder, Sprite};

use super::{Badges, Draw, On, Plate, faded, panel, quad};

impl Badges {
    /// The size in millimetres of the badge of an icon with `number`.
    fn marked_size(&self, number: Option<&Label>) -> Vec2 {
        let (tuning, em) = (self.tuning().ability, self.em());
        let side = tuning.size * em;
        // The icon leaves the same margin on its left as in a tile of its own.
        let margin = (tuning.size - tuning.icon) / 2.0 * em;
        let wide = number.map_or(0.0, |label| {
            self.width(label, tuning.numerals * em) + margin
        });
        Vec2::new(side + wide, side)
    }

    /// Writes the badge of `sprite` with `number` beside it onto `card`, where `locate` puts a
    /// badge of its size: its left edge and its middle's height. It takes its records from
    /// `left`, then from the frame's text room, and is left out whole when both are too short.
    pub(super) fn write_marked(
        &self,
        (sprite, number): (Sprite, Option<&Label>),
        locate: impl FnOnce(Vec2) -> Vec2,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let records = 2 + number.map_or(0, |label| label.pieces().len());
        let from_card = records.min(*left);
        if records > from_card && !builder.take_text_room(records - from_card) {
            return;
        }
        *left -= from_card;
        let (tuning, em) = (self.tuning().ability, self.em());
        let numerals = tuning.numerals * em;
        let size = self.marked_size(number);
        let start = locate(size);
        let raise = self.raise(&on.pose);
        let plate = Plate {
            at: start + Vec2::X * (size.x / 2.0),
            size,
            radius: tuning.radius * em,
            border: tuning.border * em,
            fill: badge::COUNTER,
            edge: color::METAL_BRIGHT,
            numerals,
        };
        panel(&plate, (card, on, raise), builder);
        let middle = start + Vec2::X * (size.y / 2.0);
        let face = quad(card, middle, Vec2::splat(tuning.icon * em), 2.0 * raise);
        builder.draw_over(
            on.band,
            Draw::icon(face, faded(color::GOLD, on.opacity), sprite),
        );
        let Some(label) = number else { return };
        let k = numerals / self.style().size;
        let mut pen = Vec2::new(start.x + size.y, start.y + numerals / 2.0);
        for piece in label.pieces() {
            let block = &self.pieces[piece.glyph];
            let _ = self.text(
                (block, self.style(), k),
                pen,
                piece.ink,
                (card, on),
                builder,
            );
            pen.x += block.width * k;
        }
    }
}
