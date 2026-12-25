//! The tile that says whether a Case is solved, first in the row of tiles at the lower left of its
//! card, where MTG Arena has a yellow badge that turns from a number into a lamp as the Case is
//! solved (`VBLoMG5n7uQ` 21:12 to 21:15). Vellum's is a lamp all along, dark until then.

use glam::{Affine3A, Vec2};
use vellum_protocol::protocol::{DesignationView, ObjectView};

use super::{Badges, Draw, On, Plate, designated, faded, panel, quad, tags::Foot};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;

impl Badges {
    /// Writes the tile onto `card` at `foot` if `object` is a Case, in the colors of a Class's
    /// level that is reached once the Case is solved, and of a later level until then. It takes
    /// its records as an ability's tile does (`write_abilities`), and nothing is written before
    /// the icon's sprite arrives.
    pub(super) fn write_case(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        const RECORDS: usize = 2;
        let (fill, edge, ink) = if designated(object, DesignationView::Solved) {
            (badge::PLAQUE_GOLD, badge::PLAQUE_BORDER, badge::PLAQUE_INK)
        } else if designated(object, DesignationView::Unsolved) {
            (
                badge::COUNTER_DISC_RIM,
                badge::COUNTER_DISC,
                color::WAY_DISABLED_INK,
            )
        } else {
            return;
        };
        let Some(sprite) = self.lamp else {
            return;
        };
        let from_card = RECORDS.min(*left);
        if RECORDS > from_card && !builder.take_text_room(RECORDS - from_card) {
            return;
        }
        *left -= from_card;
        let tuning = self.tuning().ability;
        let em = self.em();
        let size = Vec2::splat(tuning.size * em);
        let at = self.foot_place(size, tuning.gap * em, foot) + Vec2::X * (size.x / 2.0);
        let raise = self.raise(&on.pose);
        let plate = Plate {
            at,
            size,
            radius: tuning.radius * em,
            border: tuning.border * em,
            fill,
            edge,
            numerals: 0.0,
        };
        panel(&plate, (card, on, raise), builder);
        let face = quad(card, at, Vec2::splat(tuning.icon * em), 2.0 * raise);
        builder.draw_over(on.band, Draw::icon(face, faded(ink, on.opacity), sprite));
    }
}
