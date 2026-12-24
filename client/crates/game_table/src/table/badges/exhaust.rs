//! The tile of a permanent's unused exhaust abilities, first in the row of ability tiles at the
//! lower left of its card. MTG Arena puts a gold badge there until the ability is activated
//! (`4KQXE9AfCUs` 28:50). With two or more abilities left, their number is beside the battery.

use game_art::badges::Label;
use glam::{Affine3A, Vec2};
use vellum_protocol::protocol::ObjectView;

use super::{Badges, Draw, On, Plate, faded, panel, quad, tags::Foot};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;

impl Badges {
    /// Writes the tile onto `card` at `foot` if `object` has an unused exhaust ability. It
    /// takes its records as an ability's tile does (`write_abilities`), and nothing is written
    /// before the icon's sprite arrives.
    pub(super) fn write_exhaust(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let (Some(count), Some(sprite)) = (object.exhausts_left(), self.exhaust) else {
            return;
        };
        let tuning = self.tuning().ability;
        let em = self.em();
        let number = (count > 1).then(|| Label::exhaust(count));
        let numerals = tuning.numerals * em;
        let digits = number.as_ref().map_or(0, |label| label.pieces().len());
        let records = 2 + digits;
        let from_card = records.min(*left);
        if records > from_card && !builder.take_text_room(records - from_card) {
            return;
        }
        *left -= from_card;
        let side = tuning.size * em;
        // The battery leaves the same margin on its left as in a tile of its own.
        let margin = (tuning.size - tuning.icon) / 2.0 * em;
        let wide = (number.as_ref()).map_or(0.0, |label| self.width(label, numerals) + margin);
        let extent = Vec2::new(side + wide, side);
        let start = self.foot_place(extent, tuning.gap * em, foot);
        let raise = self.raise(&on.pose);
        let plate = Plate {
            at: start + Vec2::X * (extent.x / 2.0),
            size: extent,
            radius: tuning.radius * em,
            border: tuning.border * em,
            fill: badge::COUNTER,
            edge: color::METAL_BRIGHT,
            numerals,
        };
        panel(&plate, (card, on, raise), builder);
        let middle = start + Vec2::X * (side / 2.0);
        let face = quad(card, middle, Vec2::splat(tuning.icon * em), 2.0 * raise);
        builder.draw_over(
            on.band,
            Draw::icon(face, faded(color::GOLD, on.opacity), sprite),
        );
        let Some(label) = number else { return };
        let k = numerals / self.style().size;
        let mut pen = Vec2::new(start.x + side, start.y + numerals / 2.0);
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
