//! The badge of a card that counts a party: four diamonds and the size of its controller's party.
//! MTG Arena puts it at the lower left of a permanent (`5kkWu5BExSs` 24:10.5), and at the upper
//! left of a card in hand, a spell and an ability on the stack (`5kkWu5BExSs` 23:41.0).

use game_art::badges::Label;
use glam::{Affine3A, Vec2};
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::ObjectView;

use super::{BUDGET, Badges, On, tags::Foot};

impl Badges {
    /// Writes the badge onto a permanent's `card` at `foot`, if it counts a party. Nothing is
    /// written before the icon's sprite arrives.
    pub(super) fn write_party(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        card: (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let (Some(party), Some(sprite)) = (&object.party, self.party) else {
            return;
        };
        let number = Label::gold(u64::from(party.size));
        let gap = self.tuning().ability.gap * self.em();
        let place = |size| self.foot_place(size, gap, foot);
        self.write_marked((sprite, Some(&number)), place, card, left, builder);
    }

    /// Writes the badge for a party of `size` onto `card` at its left edge under the name bar,
    /// where the cards of a hand don't cover each other, or below `row` corner marks there.
    pub(super) fn write_party_corner(
        &self,
        size: u8,
        row: u8,
        card: (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let Some(sprite) = self.party else { return };
        let (em, lock, corner) = (self.em(), self.tuning().lock, self.sizes().card.half());
        let step = (self.tuning().counter.height + self.tuning().counter.gap) * em;
        let place = |size: Vec2| {
            Vec2::new(
                -corner.x + lock.left * em,
                corner.y - lock.top * em - f32::from(row) * step - size.y / 2.0,
            )
        };
        let number = Label::gold(u64::from(size));
        self.write_marked((sprite, Some(&number)), place, card, left, builder);
    }

    /// Writes the badge for a party of `size` onto the card of an ability on the stack.
    pub(in crate::table) fn write_ability_party(
        &self,
        size: u8,
        on: &On,
        builder: &mut FrameBuilder,
    ) {
        if self.pieces.is_empty() {
            return;
        }
        let mut left = BUDGET;
        self.write_party_corner(size, 0, (on.pose.upward(), on), &mut left, builder);
    }
}
