//! The badge of a card in hand or in a graveyard whose cost collects evidence: the total mana
//! value its player could exile over the number the card needs. MTG Arena puts both at the left
//! edge of the card, such as 23 over 6 (`vYdcbVfqAvQ` 58:54).

use game_art::badges::Label;
use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::EvidenceView;

use super::{Badges, On, Plate};

impl Badges {
    /// Writes the badge onto `card` at its left edge under the name bar, where the cards of a
    /// hand don't cover each other, or below `row` corner marks there.
    pub(super) fn write_evidence(
        &self,
        evidence: EvidenceView,
        (corner, row): (Vec2, u8),
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let em = self.em();
        let (tuning, lock) = (self.tuning().counter, self.tuning().lock);
        let height = tuning.height * em;
        let label = Label::evidence(evidence);
        let (numerals, width) = self.fit_label(
            &label,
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
        let _ = self.badge(&plate, (None, &label), (card, on), left, builder);
    }
}
