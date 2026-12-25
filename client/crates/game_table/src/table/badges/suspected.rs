//! The tile of a suspected creature, in the row of tiles at the lower left of its card, for both
//! players. MTG Arena puts a small badge with a hatted face there (`vYdcbVfqAvQ` 43:18,
//! `VBLoMG5n7uQ` 15:37).

use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::{DesignationView, ObjectView};

use super::{Badges, Draw, On, Plate, designated, faded, panel, quad, tags::Foot};

impl Badges {
    /// Writes the tile onto `card` at `foot` if `object` is suspected. It takes its records as an
    /// ability's tile does (`write_abilities`), and nothing is written before the icon's sprite
    /// arrives.
    pub(super) fn write_suspected(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let Some(sprite) = self.suspected else {
            return;
        };
        if !designated(object, DesignationView::Suspected) {
            return;
        }
        let from_card = (*left).min(2);
        if from_card < 2 && !builder.take_text_room(2 - from_card) {
            return;
        }
        *left -= from_card;
        let (tuning, em) = (self.tuning().ability, self.em());
        let size = Vec2::splat(tuning.size * em);
        let raise = self.raise(&on.pose);
        let at = self.foot_place(size, tuning.gap * em, foot) + Vec2::X * (size.x / 2.0);
        let plate = Plate {
            at,
            size,
            radius: tuning.radius * em,
            border: tuning.border * em,
            fill: badge::COUNTER,
            edge: color::METAL_BRIGHT,
            numerals: 0.0,
        };
        panel(&plate, (card, on, raise), builder);
        let face = quad(card, at, Vec2::splat(tuning.icon * em), 2.0 * raise);
        builder.draw_over(
            on.band,
            Draw::icon(face, faded(color::GOLD, on.opacity), sprite),
        );
    }
}
