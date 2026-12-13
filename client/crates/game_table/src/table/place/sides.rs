//! Every side a table can seat, and each side's library and graveyard, which placement walks
//! side by side, and the cards of the sides the phone pager does not show.

use vellum_protocol::protocol::{ObjectId, ObjectView, Side};

use super::{Group, Layout, MAX_SIDES, Placement, Zones, side_index};

impl Zones<'_> {
    /// How many sides the game seats: the viewer's first, then each opponent's.
    #[must_use]
    pub fn seats(&self) -> usize {
        usize::from(self.seats)
    }
}

/// Every side a table can seat, as `zone_members` walks their piles.
pub(super) const EVERY_SIDE: [Option<Side>; MAX_SIDES] = {
    let mut sides = [None; MAX_SIDES];
    let mut index = 0;
    while index < MAX_SIDES {
        #[expect(clippy::cast_possible_truncation, reason = "at most `MAX_SIDES` sides")]
        let seat = index as u8;
        sides[index] = Some(Side::new(seat));
        index += 1;
    }
    sides
};

/// `count` seats as `Zones::seats` keeps them: never fewer than two, the viewer and an
/// opponent, whose groups every table has.
pub(super) fn seats(count: usize) -> u8 {
    u8::try_from(count.clamp(2, MAX_SIDES)).expect("at most `MAX_SIDES` sides")
}

/// No side's library or graveyard, for a table whose piles are shared.
pub(super) const NO_PILES: [[&[ObjectId]; 2]; MAX_SIDES] = [[&[], &[]]; MAX_SIDES];

/// Each side's library and graveyard, by side, from `players`.
pub(super) fn side_piles<'a>(
    players: impl Iterator<Item = (Side, [&'a [ObjectId]; 2])>,
) -> [[&'a [ObjectId]; 2]; MAX_SIDES] {
    let mut piles = NO_PILES;
    for (side, pair) in players {
        piles[side_index(side)] = pair;
    }
    piles
}

/// Leaves the members of `group` that `layout` does not draw out of what the table draws, where
/// they rest: the cards of a board the phone pager does not show (`Layout::shows_member`).
pub(super) fn hide(
    placement: &mut Placement,
    group: Group,
    objects: &[&ObjectView],
    layout: &Layout,
) {
    for object in objects.iter().filter(|o| !layout.shows_member(group, o)) {
        if let Some(Some(rest)) = placement.rests.get_mut(usize::from(object.slot.0)) {
            rest.visible = false;
        }
    }
}
