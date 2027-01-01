//! The tile of a permanent's unused exhaust abilities, first in the row of ability tiles at the
//! lower left of its card. MTG Arena puts a gold badge there until the ability is activated
//! (`4KQXE9AfCUs` 28:50). With two or more abilities left, their number is beside the battery.

use game_art::badges::Label;
use glam::Affine3A;
use vellum_protocol::protocol::ObjectView;

use super::{Badges, On, tags::Foot};
use kit_frame::frame::FrameBuilder;

impl Badges {
    /// Writes the tile onto `card` at `foot` if `object` has an unused exhaust ability
    /// ([`Badges::write_marked`]). Nothing is written before the icon's sprite arrives.
    pub(super) fn write_exhaust(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        card: (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let (Some(count), Some(sprite)) = (object.exhausts_left(), self.exhaust) else {
            return;
        };
        let number = (count > 1).then(|| Label::gold(u64::from(count)));
        let gap = self.tuning().ability.gap * self.em();
        let place = |size| self.foot_place(size, gap, foot);
        self.write_marked((sprite, number.as_ref()), place, card, left, builder);
    }
}
