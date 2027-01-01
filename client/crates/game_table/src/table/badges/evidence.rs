//! The number badges at the left edge of a card outside the battlefield, where MTG Arena puts
//! them. A card whose cost collects evidence shows the total mana value its player could exile
//! over the number it needs, such as 23 over 6 (`vYdcbVfqAvQ` 58:54). A card with an undergrowth
//! ability shows the creature cards in its player's graveyard (`kvVLJ_cS_KE` 1:49). One that
//! counts a party shows its size beside an icon ([`super::party`]).

use game_art::badges::Label;
use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::ObjectView;

use super::{Badges, On, Plate};

impl Badges {
    /// Writes the badge of each count `object` has, one under the other from `row` down.
    pub(super) fn write_counts(
        &self,
        object: &ObjectView,
        (corner, row): (Vec2, u8),
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let labels = [
            object.evidence.map(Label::evidence),
            object.undergrowth.map(Label::undergrowth),
        ];
        let mut row = row;
        for label in labels.into_iter().flatten() {
            self.write_count(&label, (corner, row), (card, on), left, builder);
            row += 1;
        }
        if let Some(party) = &object.party {
            self.write_party_corner(party.size, row, (card, on), left, builder);
        }
    }

    /// Writes one badge onto `card` at its left edge under the name bar, where the cards of a
    /// hand don't cover each other, or below `row` corner marks there.
    fn write_count(
        &self,
        label: &Label,
        (corner, row): (Vec2, u8),
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let em = self.em();
        let (tuning, lock) = (self.tuning().counter, self.tuning().lock);
        let height = tuning.height * em;
        let (numerals, width) = self.fit_label(
            label,
            tuning.numerals * em,
            tuning.padding * em,
            height,
            2.0 * (corner.x - lock.left * em),
        );
        let top = corner.y - lock.top * em - f32::from(row) * (height + tuning.gap * em);
        let plate = Plate {
            at: Vec2::new(-corner.x + lock.left * em + width / 2.0, top - height / 2.0),
            size: Vec2::new(width, height),
            radius: tuning.radius * em,
            border: tuning.border * em,
            fill: badge::COUNTER,
            edge: color::METAL_BRIGHT,
            numerals,
        };
        let _ = self.badge(&plate, (None, label), (card, on), left, builder);
    }
}
