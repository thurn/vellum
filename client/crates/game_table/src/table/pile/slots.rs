//! Which slot each pile has: its place in the table's list of piles, which its element id follows.

use kit_frame::frame::REVEALED_FACE;
use vellum_protocol::protocol::{Side, ZoneName};

use super::super::MAX_SIDES;
use super::PileShown;

/// The element id of the first pile, the viewer's library: past every card's, every ability's
/// and every face's in the Revealed Cards pile. The pile slots count up from it in the order
/// of `PileShown::index`.
pub const PILE_IDS: u32 = REVEALED_FACE + (1 << 16);

/// The piles each player has of their own, even where the players share a library. They follow
/// the ordinary piles, a slot per player for each, so the ordinary piles keep their element IDs.
/// The Attraction deck comes last, because its count is on the pile and not in a float.
pub(super) const OWN_ZONES: [ZoneName; 3] =
    [ZoneName::Ante, ZoneName::Junkyard, ZoneName::AttractionDeck];
/// The slot of the first of those piles.
const FIRST_OWN: usize = 3 * (MAX_SIDES + 1);
/// How many pile slots there are.
pub const PILE_SLOTS: usize = FIRST_OWN + OWN_ZONES.len() * MAX_SIDES;
/// Something for each pile slot, in the order of `PileShown::index`. An array this long has no
/// `Default` of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileSlots<T>([T; PILE_SLOTS]);

impl<T: Copy + Default> Default for PileSlots<T> {
    fn default() -> Self {
        Self([T::default(); PILE_SLOTS])
    }
}

impl<T> std::ops::Deref for PileSlots<T> {
    type Target = [T; PILE_SLOTS];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> std::ops::DerefMut for PileSlots<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// How many of them, from the first, show their count in a float while the pointer is on them.
pub const COUNTED_PILES: usize = PILE_SLOTS - MAX_SIDES;

/// Whether each player has a pile of `zone` even where the players share the ordinary piles.
#[must_use]
pub const fn is_own_pile(zone: ZoneName) -> bool {
    matches!(
        zone,
        ZoneName::Ante | ZoneName::Junkyard | ZoneName::AttractionDeck
    )
}

/// Whether the cards of `zone` lie in a pile that a player can open and read. The cards of an
/// Attraction deck are not objects, so none lies there.
#[must_use]
pub const fn is_card_pile(zone: ZoneName) -> bool {
    matches!(
        zone,
        ZoneName::Library
            | ZoneName::Graveyard
            | ZoneName::Exile
            | ZoneName::Ante
            | ZoneName::Junkyard
    )
}

/// The zones a side has a pile for, in the order of their places in `Region::piles`.
pub(super) const ZONES: [ZoneName; 3] = [ZoneName::Library, ZoneName::Graveyard, ZoneName::Exile];

impl PileShown {
    /// The place of `side`'s pile of `zone` among the pile slots, three to a set in the order
    /// library, graveyard and exile: the viewer's set, then the next player's, then the shared
    /// piles, then each later player's. The two-player table's nine piles so come first.
    #[must_use]
    pub fn index(side: Option<Side>, zone: ZoneName) -> usize {
        if let Some(side) = side
            && let Some(own) = OWN_ZONES.iter().position(|z| *z == zone)
        {
            return FIRST_OWN + own * MAX_SIDES + side.index();
        }
        let zone = ZONES.iter().position(|z| *z == zone).unwrap_or(2);
        let set = match side {
            Some(side) if side.index() < 2 => side.index(),
            None => 2,
            Some(side) => side.index() + 1,
        };
        3 * set + zone
    }

    /// The side and zone of the pile at `index`, the inverse of `index`.
    #[must_use]
    pub fn of_index(index: usize) -> (Option<Side>, ZoneName) {
        if let Some(own) = index.checked_sub(FIRST_OWN) {
            let side = Side::new(u8::try_from(own % MAX_SIDES).expect("a few sides"));
            return (Some(side), OWN_ZONES[own / MAX_SIDES]);
        }
        let side = match index / 3 {
            set @ 0..2 => Some(set),
            2 => None,
            set => Some(set - 1),
        };
        let side = side.map(|set| Side::new(u8::try_from(set).expect("a few sides")));
        (side, ZONES[index % 3])
    }
}
